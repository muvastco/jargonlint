use crate::domain::{PosLookup, Tokenization, WordTreeLookup};
use crate::model::{
    Binding, PartsOfSpeech, Section, Span, SpanKind, TermList, TermPair, TermRuleSet, TermTally,
    TermUse, TextRuleSet, WordTree,
};
use crate::shared::{Map, NonZeroUsize, Pattern, Set, Str, StrBuf};

#[derive(Debug)]
pub struct TermLookup<'run> {
    pub rules: &'run TermRuleSet,
    pub text_rules: &'run TextRuleSet,
    pub tree: &'static WordTree,
}

impl TermLookup<'_> {
    pub fn bindings(&self, language: &str, text: &str, spans: &[Span]) -> Vec<Binding> {
        let mut rows = Vec::with_capacity(usize::MIN);
        for rule in self
            .rules
            .fields
            .iter()
            .filter(|rule| rule.languages.iter().any(|name| name.as_ref() == language))
        {
            let (mut seen, mut line) = (usize::MIN, usize::MIN);
            for (first, second) in rule.pattern.pairs(text) {
                let (field, kind) = if rule.type_first {
                    (second, first)
                } else {
                    (first, second)
                };
                let at = Str::offset(text, field);
                line += text.get(seen..at).map_or(usize::MIN, |gap| {
                    gap.matches(self.text_rules.newline).count()
                });
                seen = at;
                if in_name(spans, at)
                    && let Some(row) = self.row(text, field, kind, line)
                {
                    rows.push(row);
                }
            }
        }
        rows.sort_by_key(|row| row.field_at);
        let mut found = Vec::with_capacity(usize::MIN);
        let mut block = Vec::with_capacity(usize::MIN);
        for row in rows {
            if block.last().is_some_and(|last: &Binding| {
                row.line.saturating_sub(last.line) > self.rules.max_line_gap
            }) {
                self.block(block.split_off(usize::MIN), &mut found);
            }
            block.push(row);
        }
        self.block(block, &mut found);
        found.sort_by_key(|binding| binding.field_at);
        found
    }

    fn block(&self, mut block: Vec<Binding>, found: &mut Vec<Binding>) {
        block.sort_by(|left, right| left.suffix.cmp(&right.suffix));
        let mut keep = Vec::with_capacity(block.len());
        for rows in block.chunk_by(|left, right| left.suffix == right.suffix) {
            let good = rows.iter().filter(|row| !row.breaks).count();
            let breaks = good >= self.rules.min_siblings && good * self.rules.share >= rows.len();
            keep.extend(rows.iter().map(|row| !row.breaks || breaks));
        }
        found.extend(
            block
                .into_iter()
                .zip(keep)
                .filter_map(|(row, kept)| kept.then_some(row)),
        );
    }

    pub fn list(
        &self,
        tally: TermTally,
        terms: &Set<Str>,
        pos: &'static PartsOfSpeech,
    ) -> TermList {
        let rules = self.rules;
        let TermTally { breaks, docs, fits } = tally;
        let lone = Self::lone(breaks.iter().map(|found| (&found.owner, &found.field)));
        let mut kept: Vec<TermUse> = breaks
            .into_iter()
            .filter(|found| {
                lone.contains(&found.owner)
                    && !terms.contains(found.field.as_ref())
                    && !terms.contains(found.lead.as_ref())
            })
            .collect();
        kept.sort_by(|left, right| {
            (&left.field, &left.lead, left.file, left.line).cmp(&(
                &right.field,
                &right.lead,
                right.file,
                right.line,
            ))
        });
        let mut pairs: Vec<TermPair> = kept
            .chunk_by(|left, right| (&left.field, &left.lead) == (&right.field, &right.lead))
            .filter_map(|uses| {
                let first = uses.first()?;
                Some(TermPair {
                    field: Str::from(first.field.as_ref()),
                    lead: Str::from(first.lead.as_ref()),
                    uses: uses.iter().map(|found| (found.file, found.line)).collect(),
                })
            })
            .collect();
        for found in docs {
            if let Ok(at) = pairs.binary_search_by(|pair| {
                (pair.field.as_ref(), pair.lead.as_ref())
                    .cmp(&(found.field.as_ref(), found.lead.as_ref()))
            }) && let Some(pair) = pairs.get_mut(at)
            {
                pair.uses.push((found.file, found.line));
            }
        }
        pairs.sort_by(|left, right| {
            right
                .uses
                .len()
                .cmp(&left.uses.len())
                .then_with(|| left.field.cmp(&right.field))
        });
        let mut words: Vec<Str> = fits
            .into_iter()
            .filter(|word| {
                !terms.contains(word.as_ref())
                    && !rules.stop.contains(word)
                    && !rules.roles.contains(word)
                    && PosLookup(pos).letters(word).is_none_or(|letters| {
                        letters.contains(|letter| rules.consistent_letters.contains(letter))
                    })
                    && WordTreeLookup(self.tree)
                        .senses(word)
                        .next()
                        .is_none_or(|sense| {
                            WordTreeLookup(self.tree).pos(sense.set)
                                == Some(rules.consistent_pos.as_ref())
                        })
            })
            .collect();
        words.sort();
        let mut consistent: Vec<(Str, usize)> = words
            .chunk_by(|left, right| left == right)
            .filter_map(|same| Some((Str::from(same.first()?.as_ref()), same.len())))
            .collect();
        consistent.sort_by(|left, right| right.1.cmp(&left.1).then_with(|| left.0.cmp(&right.0)));
        consistent.truncate(rules.max_consistent);
        TermList { consistent, pairs }
    }

    pub fn lone<'row, Rows>(rows: Rows) -> Set<Str>
    where
        Rows: Iterator<Item = (&'row Str, &'row Str)>,
    {
        let mut fields: Map<&Str, Option<&Str>> = Map::with_capacity(usize::MIN);
        for (owner, field) in rows {
            let seen = fields.entry(owner).or_insert(Some(field));
            if *seen != Some(field) {
                *seen = None;
            }
        }
        fields
            .into_iter()
            .filter_map(|(owner, field)| field.map(|_| Str::from(owner.as_ref())))
            .collect()
    }

    fn row(&self, text: &str, field: &str, kind: &str, line: usize) -> Option<Binding> {
        let rules = self.rules;
        if rules.nested.is_match(kind) {
            return None;
        }
        let (_, owner) = rules.pascal.find_iter(kind).last()?;
        let type_words = self.words(owner);
        let ((lead_piece, lead), suffix) = type_words.split_first()?;
        let lower = Str::lowercase(field);
        if suffix.is_empty()
            || rules.stop.contains(&lower)
            || rules.stop.contains(lead)
            || !suffix.iter().any(|(_, word)| rules.roles.contains(word))
        {
            return None;
        }
        let field_words = self.words(field);
        let (last_piece, last) = field_words.last()?;
        if field_words.iter().any(|(_, word)| {
            rules.roles.contains(word) || suffix.iter().any(|(_, end)| end == word)
        }) {
            return None;
        }
        let mut flat = StrBuf::with_capacity(lower.len());
        lower
            .chars()
            .filter(|ch| ch.is_alphanumeric())
            .for_each(|ch| flat.push(ch));
        let flat = flat.take();
        let mut stem = Str::lowercase(owner);
        for (piece, _) in suffix.iter().rev() {
            let end = Str::lowercase(piece);
            if let Some(kept) = stem.strip_suffix(end.as_ref()) {
                stem = Str::from(kept);
            }
        }
        let fits = field_words.iter().any(|(_, word)| word == lead)
            || flat == stem
            || rules.suffixes.iter().any(|(end, base)| {
                flat.strip_suffix(end.as_ref())
                    .is_some_and(|kept| stem.strip_suffix(base.as_ref()) == Some(kept))
            })
            || stem.ends_with(flat.as_ref())
            || flat.ends_with(stem.as_ref());
        Some(Binding {
            breaks: !fits,
            field: if fits {
                Str::from(lead.as_ref())
            } else {
                Str::from(last.as_ref())
            },
            field_at: Str::offset(text, last_piece),
            lead: Str::from(lead.as_ref()),
            lead_at: Str::offset(text, lead_piece),
            line,
            owner: Str::from(owner),
            suffix: suffix
                .iter()
                .map(|(_, word)| Str::from(word.as_ref()))
                .collect(),
        })
    }

    fn section(&self, code: &Pattern, title: &str, body: &str) -> Option<Section> {
        let rules = self.rules;
        let mut all = Vec::with_capacity(usize::MIN);
        for (start, end) in code.first_groups(body) {
            let mut words: Vec<Str> = self
                .words(body.get(start..end)?)
                .into_iter()
                .map(|(_, word)| word)
                .collect();
            words.sort_unstable();
            words.dedup();
            all.append(&mut words);
        }
        all.sort_unstable();
        let counts: Vec<(&Str, usize)> = all
            .chunk_by(|left, right| left == right)
            .filter_map(|same| Some((same.first()?, same.len())))
            .collect();
        let skips: Vec<(usize, usize)> = rules
            .title_skip
            .find_iter(title)
            .map(|(at, skip)| (at, at + skip.len()))
            .collect();
        let mut words: Vec<(usize, Str)> = Vec::with_capacity(usize::MIN);
        for (piece, word) in self.words(title) {
            let at = Str::offset(title, piece);
            if !skips.iter().any(|&(start, end)| start <= at && at < end)
                && !words.iter().any(|(_, seen)| *seen == word)
            {
                words.push((at, word));
            }
        }
        let &(top, count) = counts
            .iter()
            .max_by(|left, right| left.1.cmp(&right.1).then_with(|| right.0.cmp(left.0)))?;
        let second = counts
            .iter()
            .filter(|&&(word, _)| word != top)
            .map(|&(_, other)| other)
            .fold(usize::MIN, usize::max);
        if words.is_empty()
            || words.len() > rules.max_heading_words
            || count < rules.min_code
            || count < rules.share * second
        {
            return None;
        }
        let fits = words.iter().any(|(_, word)| word == top);
        let unused = !words
            .iter()
            .any(|(_, word)| counts.iter().any(|&(used, _)| used == word));
        (fits || unused).then(|| Section {
            fits,
            top: Str::from(top.as_ref()),
            words,
        })
    }

    pub fn sections(&self, language: &str, text: &str) -> Vec<Section> {
        let rules = self.rules;
        let mut found = Vec::with_capacity(usize::MIN);
        for rule in rules
            .sections
            .iter()
            .filter(|rule| rule.languages.iter().any(|name| name.as_ref() == language))
        {
            let heads: Vec<(usize, usize)> = rule.heading.first_groups(text).collect();
            for (at, &(start, end)) in heads.iter().enumerate() {
                let stop = heads
                    .get(at + NonZeroUsize::MIN.get())
                    .map_or(text.len(), |&(next, _)| next);
                let (Some(title), Some(body)) = (text.get(start..end), text.get(start..stop))
                else {
                    continue;
                };
                if let Some(mut section) = self.section(&rule.code, title, body) {
                    for (word_at, _) in &mut section.words {
                        *word_at += start;
                    }
                    found.push(section);
                }
            }
        }
        found
    }

    pub fn stem(&self, word: &str) -> Str {
        let lower = Str::lowercase(word);
        for (end, base_end) in &self.rules.suffixes {
            if let Some(kept) = lower.strip_suffix(end.as_ref()) {
                let mut base = StrBuf::with_capacity(lower.len());
                base.push_str(kept);
                base.push_str(base_end);
                let base = base.take();
                if WordTreeLookup(self.tree).class(&base).is_some() {
                    return base;
                }
            }
        }
        lower
    }

    fn words<'text>(&self, text: &'text str) -> Vec<(&'text str, Str)> {
        Tokenization::words(self.text_rules, text)
            .map(|(_, piece)| (piece, self.stem(piece)))
            .filter(|(_, word)| word.chars().count() >= self.rules.min_word)
            .collect()
    }
}

fn in_name(spans: &[Span], at: usize) -> bool {
    spans
        .get(spans.partition_point(|span| span.end <= at))
        .is_some_and(|span| span.start <= at && span.kind == SpanKind::Name)
}
