use crate::domain::{ReadingLevel, Tokenization};
use crate::model::{
    Cut, Dictionary, FileHitSet, FilePath, GradeRuleSet, Hit, Num, Pattern, Problem, RuleSet,
    Sentence, Set, Span, SpanKind, Str, StrBuf, StripTarget, Syntax, Tally, TextRuleSet, Traversal,
    UseKind,
};

#[derive(Debug)]
pub struct Lint {
    pub dictionary: &'static Dictionary,
    pub skip_words_shorter_than: usize,
    pub skip_words_longer_than: usize,
    pub grade_rules: Option<GradeRuleSet>,
    pub keep: Vec<Pattern>,
    pub name_pick: Traversal,
    pub rules: RuleSet,
    pub strip: Vec<StripTarget>,
    pub cut_quotes_longer_than: usize,
    pub symbols: Set<char>,
    pub syntax: Syntax,
    pub text_pick: Traversal,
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
        let rules = &self.rules.words;
        let picks = self.picks(&path);
        let mut hits = Vec::with_capacity(usize::MIN);
        self.comments(text, cuts, &mut hits);
        let mut lower = StrBuf::new();
        let (mut word_spans, mut symbol_spans) = (spans, spans);
        for (line, number) in text.lines().zip(rules.first_line..) {
            for (col, piece) in Tokenization::words(rules, line) {
                let word = lowered(piece, &mut lower);
                let length = word.chars().count();
                if length >= self.skip_words_shorter_than
                    && length <= self.skip_words_longer_than
                    && !self.words.contains(word)
                    && let Some(kind) = self.kind(&mut word_spans, Str::offset(text, piece), picks)
                {
                    hits.push(Hit {
                        line: number,
                        col,
                        problem: Problem::UnknownWord {
                            word: Str::from(word),
                            kind,
                        },
                    });
                }
            }
            let start = Str::offset(text, line);
            for ((at, symbol), col) in line.char_indices().zip(rules.first_col..) {
                if !symbol.is_ascii()
                    && !self.symbols.contains(&symbol)
                    && self.kind(&mut symbol_spans, start + at, picks).is_some()
                {
                    hits.push(Hit {
                        line: number,
                        col,
                        problem: Problem::Symbol(symbol),
                    });
                }
            }
        }
        if let Some(grade_rules) = &self.grade_rules
            && grade_rules.include.matches(&path)
        {
            self.grade(text, spans, grade_rules, &mut hits);
        }
        FileHitSet::new(path, hits)
    }

    pub fn comments<'lint>(&'lint self, text: &str, cuts: &[Cut], hits: &mut Vec<Hit<'lint>>) {
        let rules = &self.rules.words;
        for cut in cuts {
            let Some(head) = text.get(..cut.comment.start) else {
                continue;
            };
            hits.push(Hit {
                line: rules.first_line + head.matches(rules.newline).count(),
                col: rules.first_col
                    + head
                        .chars()
                        .rev()
                        .take_while(|&symbol| symbol != rules.newline)
                        .count(),
                problem: Problem::Comment {
                    place: cut.place,
                    kind: cut.comment.token.kind,
                    form: cut.comment.token.form,
                },
            });
        }
    }

    fn each_use<Apply>(&self, path: &FilePath, text: &str, spans: &[Span], mut apply: Apply)
    where
        Apply: FnMut(usize, usize, &str, UseKind, bool),
    {
        let rules = &self.rules.words;
        let picks = self.picks(path);
        let mut rest = spans;
        let mut lower = StrBuf::new();
        for (line, number) in text.lines().zip(rules.first_line..) {
            for (col, piece) in Tokenization::words(rules, line) {
                if let Some(kind) = self.kind(&mut rest, Str::offset(text, piece), picks) {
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
        grade_rules: &'lint GradeRuleSet,
        hits: &mut Vec<Hit<'lint>>,
    ) {
        let rules = &self.rules.words;
        let kept: Vec<&Span> = spans
            .iter()
            .filter(|span| self.syntax.grade.contains(&span.kind))
            .collect();
        let (bytes, limit) = (
            kept.iter().map(|span| span.end - span.start).sum(),
            grade_rules.max_file_bytes,
        );
        if bytes > limit {
            hits.push(Hit {
                line: rules.first_line,
                col: rules.first_col,
                problem: Problem::Big { bytes, limit },
            });
        }
        for sentence in self.graded(text, spans) {
            self.sentence(&sentence, grade_rules, hits);
        }
    }

    pub fn graded(&self, text: &str, spans: &[Span]) -> Vec<Sentence> {
        let rules = &self.rules.words;
        let mut runs: Vec<(Span, bool)> = Vec::with_capacity(spans.len());
        let mut body = (
            StrBuf::with_capacity(text.len()),
            Vec::with_capacity(text.len()),
        );
        let mut inline = false;
        let shebang = if text.starts_with(self.rules.syntax.shebang.as_ref()) {
            text.find(rules.newline)
                .map_or(text.len(), |at| at + rules.newline.len_utf8())
        } else {
            usize::MIN
        };
        for whole in spans {
            let span = &Span {
                start: whole.start.max(shebang),
                ..*whole
            };
            let graded = self.syntax.grade.contains(&span.kind);
            let join = self.syntax.join.contains(&span.kind);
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
                        || ((self.syntax.gap_kinds.contains(&joined.kind) || inline || join)
                            && span.kind != SpanKind::Skip
                            && rules.gap.is_match(found))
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
                        for (at, newline) in part.match_indices(rules.newline) {
                            push_text(&mut body, newline, span.start + at, None);
                        }
                    }
                    joined.end = span.end;
                }
                (Some((joined, _open)), Some(gap)) if graded && span.kind == joined.kind => {
                    push_text(&mut body, gap, joined.end, None);
                    push_text(&mut body, part, span.start, decode.then_some(rules));
                    joined.end = span.end;
                }
                (last, _gap) => {
                    if last.is_some_and(|(_joined, open)| *open) {
                        for _break in usize::MIN..=usize::from(true) {
                            body.0.push(rules.newline);
                            body.1.extend(
                                (usize::MIN..rules.newline.len_utf8()).map(|_byte| span.start),
                            );
                        }
                    }
                    if graded {
                        push_text(&mut body, part, span.start, decode.then_some(rules));
                    }
                    runs.push((*span, graded));
                }
            }
            inline = joined_inline;
        }
        Tokenization::split(body.0.as_str(), &body.1, text, rules)
    }

    fn kind(&self, spans: &mut &[Span], at: usize, (text, name): (bool, bool)) -> Option<UseKind> {
        while let Some((first, rest)) = spans.split_first()
            && first.end <= at
        {
            *spans = rest;
        }
        let span = spans
            .first()
            .filter(|span| span.start <= at && self.syntax.check.contains(&span.kind))?;
        if span.kind == SpanKind::Name {
            name.then_some(UseKind::Name)
        } else {
            text.then_some(UseKind::Text)
        }
    }

    pub fn names(&self, path: &FilePath, text: &str, spans: &[Span], tally: &mut Tally<'_>) {
        self.each_use(path, text, spans, |_, _, word, kind, _| {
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

    fn sentence<'lint>(
        &'lint self,
        sentence: &Sentence,
        grade_rules: &'lint GradeRuleSet,
        hits: &mut Vec<Hit<'lint>>,
    ) {
        let rules = &self.rules.words;
        let words = sentence
            .text
            .split_whitespace()
            .filter(|word| word.chars().any(char::is_alphabetic))
            .count();
        if words < grade_rules.skip_sentences_shorter_than {
            return;
        }
        let snippet = || Str::snippet(&sentence.text, self.cut_quotes_longer_than, rules.ellipsis);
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
        let count = rules.negative_words.find_iter(&sentence.text).count();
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
        let grades = ReadingLevel::grades(&sentence.text, self.dictionary, &self.rules);
        let over = grades
            .iter()
            .filter(|grade| **grade > grade_rules.max_grade)
            .count();
        if over >= grade_rules.formulas_over_grade {
            let formulas = grades.len();
            let mean = (grades.into_iter().sum::<Num>() / Num::from(formulas))
                .round(&self.rules.rounding_scale);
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

    pub fn tally(&self, text: &str, tally: &mut Tally<'_>) {
        let mut lower = StrBuf::new();
        for line in text.lines() {
            for (_, piece) in Tokenization::words(&self.rules.words, line) {
                tally.add(lowered(piece, &mut lower));
            }
        }
    }

    pub fn target(&self, path: &FilePath) -> Option<&StripTarget> {
        self.strip.iter().find(|target| target.files.matches(path))
    }

    pub fn texts(
        &self,
        path: &FilePath,
        text: &str,
        spans: &[Span],
        (texts, upper): (&mut Tally<'_>, &mut Tally<'_>),
    ) {
        self.each_use(path, text, spans, |_, _, word, kind, is_upper| {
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
        self.each_use(&path, text, spans, |line, col, word, kind, _| {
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
    decode: Option<&TextRuleSet>,
) {
    let mut chars = part.char_indices().peekable();
    while let Some((at, mut ch)) = chars.next() {
        if let Some(plain) = decode.filter(|rules| ch == rules.escape).and_then(|rules| {
            let (_at, next) = chars.next_if(|(_at, next)| rules.escapes.contains_key(next))?;
            rules.escapes.get(&next).copied()
        }) {
            ch = plain;
        }
        out.push(ch);
        from.extend((usize::MIN..ch.len_utf8()).map(|_byte| start + at));
    }
}
