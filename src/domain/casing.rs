use crate::model::{
    AppError, DerivedTag, NameCase, NameRule, NameRuleSet, NameScope, NameSet, PathConfig, Pattern,
    Render, RunError, Str, StrBuf,
};

#[derive(Debug)]
pub struct Casing;

impl Casing {
    fn affixed(
        rules: &NameRuleSet,
        pieces: &[&str],
        affixes: &[Str],
        front: bool,
    ) -> Option<usize> {
        if affixes.is_empty() {
            return Some(usize::MIN);
        }
        affixes.iter().find_map(|affix| {
            let words = Self::words(rules, affix);
            let count = words.len();
            let ends = if front {
                pieces.get(..count)
            } else {
                pieces.get(pieces.len().checked_sub(count)?..)
            }?;
            ends.iter()
                .map(|piece| Str::lowercase(piece))
                .eq(words)
                .then_some(count)
        })
    }

    fn check(rules: &NameRuleSet) -> AppError<()> {
        let mut cases: Vec<(&Str, &NameCase)> = rules.cases.iter().collect();
        cases.sort_by(|left, right| left.0.cmp(right.0));
        for (name, case) in cases {
            for style in case.first.iter().chain(&case.rest).chain(&case.numbers) {
                if !rules.styles.contains_key(style) {
                    return Err(RunError::NameStyle {
                        case: Str::from(name.as_ref()),
                        style: Str::from(style.as_ref()),
                    });
                }
            }
            if case.pattern.is_none() && !Self::probe(rules, case) {
                return Err(RunError::NameProbe {
                    case: Str::from(name.as_ref()),
                });
            }
        }
        let mut derived: Vec<(&Str, &DerivedTag)> = rules.derived.iter().collect();
        derived.sort_by(|left, right| left.0.cmp(right.0));
        if let Some(kind) = derived
            .into_iter()
            .flat_map(|(_name, tag)| [Some(&tag.base), tag.is.as_ref()])
            .flatten()
            .find(|kind| !rules.word_kinds.contains_key(*kind))
        {
            return Err(RunError::NameKind {
                kind: Str::from(kind.as_ref()),
            });
        }
        let mut words: Vec<(&Str, &Vec<Str>)> = rules.kinds_of.iter().collect();
        words.sort_by(|left, right| left.0.cmp(right.0));
        if let Some(kind) = words
            .into_iter()
            .flat_map(|(_word, kinds)| kinds)
            .find(|kind| {
                !rules.word_kinds.contains_key(*kind) && !rules.derived.contains_key(*kind)
            })
        {
            return Err(RunError::NameKind {
                kind: Str::from(kind.as_ref()),
            });
        }
        let mut sets: Vec<&Str> = rules.word_sets.keys().collect();
        sets.sort();
        if let Some(set) = sets
            .into_iter()
            .find(|set| rules.word_kinds.contains_key(*set) || rules.derived.contains_key(*set))
        {
            return Err(RunError::NameSet {
                set: Str::from(set.as_ref()),
            });
        }
        let mut presets: Vec<(&Str, &NameSet)> = rules.presets.iter().collect();
        presets.sort_by(|left, right| left.0.cmp(right.0));
        for (_name, set) in presets {
            Self::check_set(rules, set)?;
        }
        Ok(())
    }

    fn check_kinds(rules: &NameRuleSet, kinds: &[Str]) -> AppError<()> {
        if let Some(kind) = kinds.iter().find(|kind| {
            !rules.word_kinds.contains_key(*kind)
                && !rules.derived.contains_key(*kind)
                && !rules.word_sets.contains_key(*kind)
        }) {
            return Err(RunError::NameKind {
                kind: Str::from(kind.as_ref()),
            });
        }
        Ok(())
    }

    pub fn check_names(rules: &NameRuleSet, names: &PathConfig) -> AppError<()> {
        Self::check(rules)?;
        if let Some(preset) = names
            .presets
            .iter()
            .find(|preset| !rules.presets.contains_key(*preset))
        {
            return Err(RunError::NamePreset {
                preset: Str::from(preset.as_ref()),
            });
        }
        Self::check_kinds(rules, &names.word_kinds)?;
        Self::check_set(rules, &names.set)
    }

    fn check_scope(rules: &NameRuleSet, scope: &NameScope) -> AppError<()> {
        let mut ends: Vec<_> = scope.ends.iter().collect();
        ends.sort_by(|left, right| left.0.cmp(right.0));
        let all = ends
            .into_iter()
            .flat_map(|(_end, list)| list)
            .chain(&scope.files)
            .chain(&scope.folders);
        for rule in all {
            let Some(case) = rules.cases.get(&rule.case) else {
                return Err(RunError::NameCase {
                    case: Str::from(rule.case.as_ref()),
                });
            };
            if case.pattern.is_some() && !(rule.prefix.is_empty() && rule.suffix.is_empty()) {
                return Err(RunError::NameAffix {
                    case: Str::from(rule.case.as_ref()),
                });
            }
            Self::check_kinds(rules, &rule.first)?;
            Self::check_kinds(rules, &rule.last)?;
            Self::check_kinds(rules, &rule.each)?;
        }
        Ok(())
    }

    fn check_set(rules: &NameRuleSet, set: &NameSet) -> AppError<()> {
        Self::check_scope(rules, &set.scope)?;
        set.paths
            .iter()
            .try_for_each(|(_path, scope)| Self::check_scope(rules, scope))
    }

    pub fn matched<'name>(
        rules: &NameRuleSet,
        rule: &NameRule,
        stem: &'name str,
    ) -> Option<Vec<&'name str>> {
        let case = rules.cases.get(&rule.case)?;
        let pieces = Self::split(rules, case, stem)?;
        let front = Self::affixed(rules, &pieces, &rule.prefix, true)?;
        let back = Self::affixed(rules, &pieces, &rule.suffix, false)?;
        let core = pieces.get(front..pieces.len().checked_sub(back)?)?;
        (!core.is_empty()).then(|| core.to_vec())
    }

    pub fn pieces(text: &str) -> Vec<&str> {
        let mut pieces = Vec::new();
        let mut start = usize::MIN;
        let mut upper_before: Option<bool> = None;
        let chars: Vec<(usize, char)> = text.char_indices().collect();
        for (index, &(at, ch)) in chars.iter().enumerate() {
            if !ch.is_alphanumeric() {
                continue;
            }
            let upper = Self::upper(ch);
            if upper && let Some(before) = upper_before {
                let next_lower = chars
                    .iter()
                    .skip(index + usize::from(true))
                    .map(|&(_at, after)| after)
                    .find(|after| after.is_alphanumeric())
                    .is_some_and(char::is_lowercase);
                if (!before || next_lower)
                    && let Some(piece) = text.get(start..at)
                {
                    pieces.push(piece);
                    start = at;
                }
            }
            upper_before = Some(upper);
        }
        if let Some(piece) = text.get(start..) {
            pieces.push(piece);
        }
        pieces
    }

    fn probe(rules: &NameRuleSet, case: &NameCase) -> bool {
        let count = case
            .max_words
            .map_or(rules.probe.len(), |most| most.min(rules.probe.len()));
        let Some(words) = rules.probe.get(..count) else {
            return false;
        };
        let words: Vec<&str> = words.iter().map(AsRef::as_ref).collect();
        if words.is_empty() {
            return false;
        }
        Self::render(rules, case, &words)
            .and_then(|name| {
                Self::split(rules, case, &name).map(|pieces| {
                    pieces
                        .iter()
                        .map(|piece| Str::lowercase(piece))
                        .eq(words.iter().map(|word| Str::from(*word)))
                })
            })
            .is_some_and(|same| same)
    }

    pub fn render(rules: &NameRuleSet, case: &NameCase, words: &[&str]) -> Option<Str> {
        if case.pattern.is_some() || words.is_empty() {
            return None;
        }
        let mut name = StrBuf::new();
        for (index, word) in words.iter().enumerate() {
            if index > usize::MIN {
                name.push_str(&case.separator);
            }
            if Self::styled(rules, &case.numbers, word) {
                name.push_str(word);
                continue;
            }
            let styles = if index == usize::MIN {
                &case.first
            } else {
                &case.rest
            };
            let style = rules.styles.get(styles.first()?)?;
            Self::render_word(style.render, word, &mut name);
        }
        Some(name.take())
    }

    fn render_word(render: Render, word: &str, name: &mut StrBuf) {
        match render {
            Render::Keep => name.push_str(word),
            Render::Lower => word
                .chars()
                .flat_map(char::to_lowercase)
                .for_each(|ch| name.push(ch)),
            Render::Upper => word
                .chars()
                .flat_map(char::to_uppercase)
                .for_each(|ch| name.push(ch)),
            Render::Title => {
                let mut chars = word.chars();
                if let Some(first) = chars.next() {
                    let mut upper = first.to_uppercase();
                    if let Some(head) = upper.next() {
                        name.push(head);
                    }
                    upper
                        .chain(chars)
                        .flat_map(char::to_lowercase)
                        .for_each(|ch| name.push(ch));
                }
            }
        }
    }

    pub fn split<'name>(
        rules: &NameRuleSet,
        case: &NameCase,
        name: &'name str,
    ) -> Option<Vec<&'name str>> {
        if name.is_empty() {
            return None;
        }
        if let Some(pattern) = &case.pattern {
            return pattern.is_match(name).then(|| vec![name]);
        }
        let pieces = if case.separator.is_empty() {
            Self::pieces(name)
        } else {
            name.split(case.separator.as_ref()).collect()
        };
        if case.max_words.is_some_and(|most| pieces.len() > most) {
            return None;
        }
        let fits = pieces.iter().enumerate().all(|(index, piece)| {
            let styles = if index == usize::MIN {
                &case.first
            } else {
                &case.rest
            };
            Self::styled(rules, styles, piece) || Self::styled(rules, &case.numbers, piece)
        });
        fits.then_some(pieces)
    }

    pub fn styled(rules: &NameRuleSet, styles: &[Str], word: &str) -> bool {
        styles.iter().any(|style| {
            rules
                .styles
                .get(style)
                .is_some_and(|style| style.pattern.is_match(word))
        })
    }

    pub fn unwrap<'scope, Sigils>(sigils: Sigils, name: &str) -> Option<(usize, usize)>
    where
        Sigils: IntoIterator<Item = &'scope Pattern>,
    {
        sigils
            .into_iter()
            .find(|sigil| sigil.is_match(name))
            .map_or(Some((usize::MIN, name.len())), |sigil| {
                sigil.first_groups(name).next()
            })
    }

    fn upper(ch: char) -> bool {
        ch.is_uppercase() || (!ch.is_lowercase() && ch.to_lowercase().ne([ch]))
    }

    pub fn words(rules: &NameRuleSet, name: &str) -> Vec<Str> {
        rules
            .word
            .find_iter(name)
            .flat_map(|(_at, run)| Self::pieces(run))
            .map(Str::lowercase)
            .collect()
    }
}
