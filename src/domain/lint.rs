use crate::domain::{FileHitSet, Parsing, ReadingLevel, Tally, TermLookup, Tokenization};
use crate::model::{
    Config, Cut, GradeRuleSet, Hit, Problem, Sentence, Span, SpanKind, StripTarget, TermSet,
    TermTally, TermUse, UseKind, WordConfig, WordTree,
};
use crate::shared::{Dictionary, FilePath, Num, PickTree, Set, Str, StrBuf};

#[derive(Debug)]
pub struct Lint {
    pub config: Config,
    pub dictionary: &'static Dictionary,
    pub grade_rules: Option<GradeRuleSet>,
    pub name_pick: PickTree,
    pub size_pick: PickTree,
    pub strip: Vec<StripTarget>,
    pub symbol_pick: PickTree,
    pub symbols: Set<char>,
    pub terms: Option<TermSet>,
    pub text_pick: PickTree,
    pub words: Set<Str>,
}

impl Lint {
    pub fn check(
        &self,
        path: FilePath,
        text: &str,
        spans: &[Span],
        cuts: &[Cut],
    ) -> FileHitSet<'_> {
        let words = &self.config.words;
        let picks = self.picks(&path);
        let symbols = self.symbol_pick.matches(&path);
        let mut hits = Vec::with_capacity(usize::MIN);
        self.comments(text, cuts, &mut hits);
        let mut lower = StrBuf::new();
        let (mut word_spans, mut symbol_spans) = (spans, spans);
        for (line, number) in text.lines().zip(words.first_line..) {
            for (col, piece) in Tokenization::words(words, line) {
                let word = lowered(piece, &mut lower);
                let length = word.chars().count();
                if length >= self.config.words.skip_shorter_than
                    && length <= self.config.words.skip_longer_than
                    && !self.words.contains(word)
                    && let Some(kind) = self.kind(&mut word_spans, Str::offset(text, piece), picks)
                {
                    let problem = self.synonym(word).map_or_else(
                        || Problem::UnknownWord {
                            word: Str::from(word),
                            kind,
                        },
                        |term| Problem::Term {
                            term,
                            word: Str::from(word),
                        },
                    );
                    hits.push(Hit {
                        line: number,
                        col,
                        problem,
                    });
                }
            }
            let start = Str::offset(text, line);
            let mut run_end = None;
            for ((at, symbol), col) in line.char_indices().zip(words.first_col..) {
                if symbols
                    && !symbol.is_ascii()
                    && !self.symbols.contains(&symbol)
                    && self.kind(&mut symbol_spans, start + at, picks).is_some()
                {
                    if run_end == Some(at)
                        && let Some(Problem::Symbol(run)) =
                            hits.last_mut().map(|hit| &mut hit.problem)
                    {
                        run.0.push(symbol);
                    } else {
                        let mut run = StrBuf::new();
                        run.push(symbol);
                        hits.push(Hit {
                            line: number,
                            col,
                            problem: Problem::Symbol(run.take()),
                        });
                    }
                    run_end = Some(at + symbol.len_utf8());
                }
            }
        }
        if let Some(grade_rules) = &self.grade_rules
            && grade_rules.include.matches(&path)
        {
            let sized = self.size_pick.matches(&path);
            self.grade(text, spans, (grade_rules, sized), &mut hits);
        }
        let mut heads = Vec::with_capacity(usize::MIN);
        if let Some(terms) = &self.terms {
            self.terms(&path, text, spans, terms, (&mut hits, &mut heads));
        }
        let mut found = FileHitSet::new(path, hits);
        found.heads = heads;
        found
    }

    pub fn comments<'lint>(&'lint self, text: &str, cuts: &[Cut], hits: &mut Vec<Hit<'lint>>) {
        for cut in cuts {
            let Some((line, col)) = self.place(text, cut.comment.start) else {
                continue;
            };
            hits.push(Hit {
                line,
                col,
                problem: Problem::Comment {
                    place: cut.place,
                    kind: cut.comment.token.kind,
                    form: cut.comment.token.form,
                },
            });
        }
    }

    fn each_use<Apply>(
        &self,
        path: &FilePath,
        text: &str,
        spans: &[Span],
        every: bool,
        mut apply: Apply,
    ) where
        Apply: FnMut(usize, usize, &str, UseKind, bool),
    {
        let words = &self.config.words;
        let picks = self.picks(path);
        let mut rest = spans;
        let mut lower = StrBuf::new();
        for (line, number) in text.lines().zip(words.first_line..) {
            for (col, piece) in Tokenization::words(words, line) {
                let kind = self.kind(&mut rest, Str::offset(text, piece), picks);
                if let Some(kind) = kind.or_else(|| every.then_some(UseKind::Text)) {
                    let upper = piece.starts_with(char::is_uppercase)
                        && line
                            .get(..Str::offset(line, piece))
                            .and_then(|before| before.trim_end().chars().next_back())
                            .is_some_and(char::is_alphabetic);
                    apply(number, col, lowered(piece, &mut lower), kind, upper);
                }
            }
        }
    }

    fn grade<'lint>(
        &'lint self,
        text: &str,
        spans: &[Span],
        (grade_rules, sized): (&'lint GradeRuleSet, bool),
        hits: &mut Vec<Hit<'lint>>,
    ) {
        let words = &self.config.words;
        let kept: Vec<&Span> = spans
            .iter()
            .filter(|span| self.config.syntax.grade.contains(&span.kind))
            .collect();
        let (bytes, limit) = (
            kept.iter().map(|span| span.end - span.start).sum(),
            grade_rules.max_file_bytes,
        );
        if sized && bytes > limit {
            hits.push(Hit {
                line: words.first_line,
                col: words.first_col,
                problem: Problem::Big { bytes, limit },
            });
        }
        for sentence in self.graded(text, spans) {
            self.sentence(&sentence, grade_rules, hits);
        }
    }

    pub fn graded(&self, text: &str, spans: &[Span]) -> Vec<Sentence> {
        let words = &self.config.words;
        let mut runs: Vec<(Span, bool)> = Vec::with_capacity(spans.len());
        let mut body = (
            StrBuf::with_capacity(text.len()),
            Vec::with_capacity(text.len()),
        );
        let mut inline = false;
        let shebang = if text.starts_with(self.config.syntax.shebang.as_ref()) {
            text.find(words.newline)
                .map_or(text.len(), |at| at + words.newline.len_utf8())
        } else {
            usize::MIN
        };
        for whole in spans {
            let span = &Span {
                start: whole.start.max(shebang),
                ..*whole
            };
            let graded = self.config.syntax.grade.contains(&span.kind);
            let join = self.config.syntax.join.contains(&span.kind);
            let (Some(part), last) = (
                text.get(span.start..span.end)
                    .filter(|part| !part.is_empty()),
                runs.last_mut(),
            ) else {
                continue;
            };
            let gap = last.as_ref().and_then(|(joined, _open)| {
                text.get(joined.end..span.start).filter(|found| {
                    found.trim().is_empty()
                        || ((self.config.syntax.gap_kinds.contains(&joined.kind) || inline || join)
                            && span.kind != SpanKind::Skip
                            && words.gap.is_match(found))
                })
            });
            let in_hole = inline
                && !graded
                && span.kind != SpanKind::Skip
                && gap.is_some_and(|found| found.trim().is_empty());
            let joined_inline = gap.is_some() && (join || in_hole);
            let decode = span.kind == SpanKind::Quoted;
            match (last, gap) {
                (Some((joined, open)), Some(gap)) if joined_inline => {
                    if *open {
                        push_text(&mut body, gap, joined.end, None);
                        for (at, newline) in part.match_indices(words.newline) {
                            push_text(&mut body, newline, span.start + at, None);
                        }
                    }
                    joined.end = span.end;
                }
                (Some((joined, _open)), Some(gap)) if graded && span.kind == joined.kind => {
                    push_text(&mut body, gap, joined.end, None);
                    push_text(&mut body, part, span.start, decode.then_some(words));
                    joined.end = span.end;
                }
                (last, _gap) => {
                    if last.is_some_and(|(_joined, open)| *open) {
                        for _break in usize::MIN..=usize::from(true) {
                            body.0.push(words.newline);
                            body.1.extend(
                                (usize::MIN..words.newline.len_utf8()).map(|_byte| span.start),
                            );
                        }
                    }
                    if graded {
                        push_text(&mut body, part, span.start, decode.then_some(words));
                    }
                    runs.push((*span, graded));
                }
            }
            inline = joined_inline;
        }
        Tokenization::split(body.0.as_str(), &body.1, text, words)
    }

    fn kind(&self, spans: &mut &[Span], at: usize, (text, name): (bool, bool)) -> Option<UseKind> {
        while let Some((first, rest)) = spans.split_first()
            && first.end <= at
        {
            *spans = rest;
        }
        let span = spans
            .first()
            .filter(|span| span.start <= at && self.config.syntax.check.contains(&span.kind))?;
        if span.kind == SpanKind::Name {
            name.then_some(UseKind::Name)
        } else {
            text.then_some(UseKind::Text)
        }
    }

    pub const fn lookup(&self, tree: &'static WordTree) -> TermLookup<'_> {
        TermLookup {
            terms: &self.config.terms,
            words: &self.config.words,
            tree,
        }
    }

    pub fn names(&self, path: &FilePath, text: &str, spans: &[Span], tally: &mut Tally<'_>) {
        self.each_use(path, text, spans, false, |_, _, word, kind, _| {
            if kind == UseKind::Name {
                tally.add(word);
            }
        });
    }

    fn picks(&self, path: &FilePath) -> (bool, bool) {
        let picks = (self.text_pick.matches(path), self.name_pick.matches(path));
        if picks == (false, false) {
            (true, true)
        } else {
            picks
        }
    }

    fn place(&self, text: &str, at: usize) -> Option<(usize, usize)> {
        let words = &self.config.words;
        let head = text.get(..at)?;
        Some((
            words.first_line + head.matches(words.newline).count(),
            words.first_col
                + head
                    .chars()
                    .rev()
                    .take_while(|&symbol| symbol != words.newline)
                    .count(),
        ))
    }

    fn sentence<'lint>(
        &'lint self,
        sentence: &Sentence,
        grade_rules: &'lint GradeRuleSet,
        hits: &mut Vec<Hit<'lint>>,
    ) {
        let config = &self.config.words;
        let words = sentence
            .text
            .split_whitespace()
            .filter(|word| word.chars().any(char::is_alphabetic))
            .count();
        if words < grade_rules.skip_sentences_shorter_than {
            return;
        }
        let snippet = || {
            Str::snippet(
                &sentence.text,
                self.config.output.cut_quotes_longer_than,
                config.ellipsis,
            )
        };
        if words > grade_rules.max_words {
            hits.push(Hit {
                line: sentence.line,
                col: sentence.col,
                problem: Problem::Long {
                    words,
                    limit: grade_rules.max_words,
                    sentence: snippet(),
                },
            });
        }
        let count = config.negative_words.find_iter(&sentence.text).count();
        if count > grade_rules.max_negative_words {
            hits.push(Hit {
                line: sentence.line,
                col: sentence.col,
                problem: Problem::NegativeWords {
                    count,
                    limit: grade_rules.max_negative_words,
                    sentence: snippet(),
                },
            });
        }
        let grades = ReadingLevel::grades(&sentence.text, self.dictionary, &self.config);
        let over = grades
            .iter()
            .filter(|grade| **grade > grade_rules.max_grade)
            .count();
        if over >= grade_rules.formulas_over_grade {
            let formulas = grades.len();
            let mean = (grades.into_iter().sum::<Num>() / Num::from(formulas))
                .round(&self.config.grade.rounding_scale);
            hits.push(Hit {
                line: sentence.line,
                col: sentence.col,
                problem: Problem::Grade {
                    mean,
                    over,
                    formulas,
                    limit: &grade_rules.max_grade,
                    sentence: snippet(),
                },
            });
        }
    }

    fn synonym(&self, word: &str) -> Option<Str> {
        let terms = self.terms.as_ref()?;
        let lookup = self.lookup(terms.tree);
        terms
            .synonyms
            .get(lookup.stem(word).as_ref())
            .map(|term| Str::from(term.as_ref()))
    }

    pub fn tally(&self, text: &str, tally: &mut Tally<'_>) {
        let mut lower = StrBuf::new();
        for line in text.lines() {
            for (_, piece) in Tokenization::words(&self.config.words, line) {
                tally.add(lowered(piece, &mut lower));
            }
        }
    }

    pub fn target(&self, path: &FilePath) -> Option<&StripTarget> {
        self.strip.iter().find(|target| target.files.matches(path))
    }

    pub fn term_tally(
        &self,
        (file, path): (usize, &FilePath),
        text: &str,
        spans: &[Span],
        tree: &'static WordTree,
        tally: &mut TermTally,
    ) {
        let Ok(Some(language)) = Parsing::language(path, text, &self.config.syntax) else {
            return;
        };
        let lookup = self.lookup(tree);
        for binding in lookup.bindings(language, text, spans) {
            if !binding.breaks {
                tally.fits.push(binding.lead);
                continue;
            }
            if let Some((line, _)) = self.place(text, binding.field_at) {
                tally.breaks.push(TermUse {
                    field: binding.field,
                    file,
                    lead: binding.lead,
                    line,
                    owner: binding.owner,
                });
            }
        }
        for section in lookup.sections(language, text) {
            if section.fits {
                tally.fits.push(section.top);
                continue;
            }
            for (at, word) in section.words {
                if let Some((line, _)) = self.place(text, at) {
                    tally.docs.push(TermUse {
                        field: Str::from(section.top.as_ref()),
                        file,
                        lead: word,
                        line,
                        owner: Str::from(<&str>::default()),
                    });
                }
            }
        }
    }

    fn terms<'lint>(
        &'lint self,
        path: &FilePath,
        text: &str,
        spans: &[Span],
        terms: &TermSet,
        (hits, heads): (&mut Vec<Hit<'lint>>, &mut Vec<Hit<'lint>>),
    ) {
        let Ok(Some(language)) = Parsing::language(path, text, &self.config.syntax) else {
            return;
        };
        let lookup = self.lookup(terms.tree);
        let (mut found, mut heading) = (
            Vec::with_capacity(usize::MIN),
            Vec::with_capacity(usize::MIN),
        );
        let bindings = lookup.bindings(language, text, spans);
        let breaks = || bindings.iter().filter(|binding| binding.breaks);
        let lone = TermLookup::lone(breaks().map(|binding| (&binding.owner, &binding.field)));
        for binding in breaks().filter(|binding| lone.contains(&binding.owner)) {
            match (
                terms.words.contains(binding.field.as_ref()),
                terms.words.contains(binding.lead.as_ref()),
            ) {
                (true, false) => found.push((binding.lead_at, &binding.field, &binding.lead)),
                (false, true) => found.push((binding.field_at, &binding.lead, &binding.field)),
                _ => {}
            }
        }
        let sections = lookup.sections(language, text);
        let config = &self.config.terms;
        for section in sections
            .iter()
            .filter(|section| !section.fits && terms.words.contains(section.top.as_ref()))
        {
            for (at, word) in &section.words {
                if !terms.words.contains(word.as_ref())
                    && !config.stop.contains(word)
                    && !config.roles.contains(word)
                {
                    heading.push((*at, &section.top, word));
                }
            }
        }
        for (kept, places) in [(hits, found), (heads, heading)] {
            for (at, term, word) in places {
                if let Some((line, col)) = self.place(text, at) {
                    kept.push(Hit {
                        line,
                        col,
                        problem: Problem::Term {
                            term: Str::from(term.as_ref()),
                            word: Str::from(word.as_ref()),
                        },
                    });
                }
            }
        }
    }

    pub fn texts(
        &self,
        path: &FilePath,
        text: &str,
        spans: &[Span],
        (texts, upper): (&mut Tally<'_>, &mut Tally<'_>),
    ) {
        self.each_use(path, text, spans, false, |_, _, word, kind, is_upper| {
            if kind == UseKind::Text {
                texts.add(word);
                if is_upper {
                    upper.add(word);
                }
            }
        });
    }

    pub fn uses(
        &self,
        path: FilePath,
        text: &str,
        spans: &[Span],
        drop: &Set<&str>,
    ) -> FileHitSet<'_> {
        let mut hits = Vec::with_capacity(usize::MIN);
        self.each_use(&path, text, spans, true, |line, col, word, kind, _| {
            if drop.contains(word) {
                hits.push(Hit {
                    line,
                    col,
                    problem: Problem::Use {
                        word: Str::from(word),
                        kind,
                    },
                });
            }
        });
        FileHitSet::new(path, hits)
    }
}

fn lowered<'word>(piece: &'word str, lower: &'word mut StrBuf) -> &'word str {
    if piece.chars().any(|ch| ch.to_lowercase().ne([ch])) {
        lower.clear();
        piece
            .chars()
            .flat_map(char::to_lowercase)
            .for_each(|ch| lower.push(ch));
        lower.as_str()
    } else {
        piece
    }
}

fn push_text(
    (out, from): &mut (StrBuf, Vec<usize>),
    part: &str,
    start: usize,
    decode: Option<&WordConfig>,
) {
    let mut chars = part.char_indices().peekable();
    while let Some((at, mut ch)) = chars.next() {
        if let Some(plain) = decode.filter(|words| ch == words.escape).and_then(|words| {
            let (_at, next) = chars.next_if(|(_at, next)| words.escapes.contains_key(next))?;
            words.escapes.get(&next).copied()
        }) {
            ch = plain;
        }
        out.push(ch);
        from.extend((usize::MIN..ch.len_utf8()).map(|_byte| start + at));
    }
}
