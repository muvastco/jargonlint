use crate::model::{
    AppError, NameCase, NameRule, NameScope, NameSet, PathConfig, Render, RunError,
};
use crate::shared::{Pattern, Str, StrBuf};

#[derive(Debug)]
pub struct Casing;

impl Casing {
    fn affixed(
        config: &PathConfig,
        pieces: &[&str],
        affixes: &[Str],
        front: bool,
    ) -> Option<usize> {
        if affixes.is_empty() {
            return Some(usize::MIN);
        }
        affixes.iter().find_map(|affix| {
            let words = Self::words(config, affix);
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

    fn check(config: &PathConfig) -> AppError<()> {
        let mut cases: Vec<(&Str, &NameCase)> = config.cases.iter().collect();
        cases.sort_by(|left, right| left.0.cmp(right.0));
        for (name, case) in cases {
            for style in case.first.iter().chain(&case.rest).chain(&case.numbers) {
                if !config.styles.contains_key(style) {
                    return Err(RunError::NameStyle {
                        case: Str::from(name.as_ref()),
                        style: Str::from(style.as_ref()),
                    });
                }
            }
            if case.pattern.is_none() && !Self::probe(config, case) {
                return Err(RunError::NameProbe {
                    case: Str::from(name.as_ref()),
                });
            }
        }
        let mut words: Vec<(&Str, &Vec<Str>)> = config.kinds_of.iter().collect();
        words.sort_by(|left, right| left.0.cmp(right.0));
        if let Some(kind) = words
            .into_iter()
            .flat_map(|(_word, kinds)| kinds)
            .find(|kind| !config.kind_letters.contains_key(*kind))
        {
            return Err(RunError::NameKind {
                kind: Str::from(kind.as_ref()),
            });
        }
        let mut sets: Vec<&Str> = config.word_sets.keys().collect();
        sets.sort();
        if let Some(set) = sets
            .into_iter()
            .find(|set| config.kind_letters.contains_key(*set))
        {
            return Err(RunError::NameSet {
                set: Str::from(set.as_ref()),
            });
        }
        let mut presets: Vec<(&Str, &NameSet)> = config.preset.iter().collect();
        presets.sort_by(|left, right| left.0.cmp(right.0));
        for (_name, set) in presets {
            Self::check_set(config, set)?;
        }
        Ok(())
    }

    fn check_kinds(config: &PathConfig, kinds: &[Str]) -> AppError<()> {
        if let Some(kind) = kinds.iter().find(|kind| {
            !config.kind_letters.contains_key(*kind) && !config.word_sets.contains_key(*kind)
        }) {
            return Err(RunError::NameKind {
                kind: Str::from(kind.as_ref()),
            });
        }
        Ok(())
    }

    pub fn check_names(config: &PathConfig) -> AppError<()> {
        Self::check(config)?;
        if let Some(preset) = config
            .presets
            .iter()
            .find(|preset| !config.preset.contains_key(*preset))
        {
            return Err(RunError::NamePreset {
                preset: Str::from(preset.as_ref()),
            });
        }
        Self::check_kinds(config, &config.word_kinds)?;
        Self::check_set(config, &config.set)
    }

    fn check_scope(config: &PathConfig, scope: &NameScope) -> AppError<()> {
        let mut ends: Vec<_> = scope.ends.iter().collect();
        ends.sort_by(|left, right| left.0.cmp(right.0));
        let all = ends
            .into_iter()
            .flat_map(|(_end, list)| list)
            .chain(&scope.files)
            .chain(&scope.folders);
        for rule in all {
            let Some(case) = config.cases.get(&rule.case) else {
                return Err(RunError::NameCase {
                    case: Str::from(rule.case.as_ref()),
                });
            };
            if case.pattern.is_some() && !(rule.prefix.is_empty() && rule.suffix.is_empty()) {
                return Err(RunError::NameAffix {
                    case: Str::from(rule.case.as_ref()),
                });
            }
            Self::check_kinds(config, &rule.first)?;
            Self::check_kinds(config, &rule.last)?;
            Self::check_kinds(config, &rule.each)?;
        }
        Ok(())
    }

    fn check_set(config: &PathConfig, set: &NameSet) -> AppError<()> {
        Self::check_scope(config, &set.scope)?;
        set.paths
            .iter()
            .try_for_each(|(_path, scope)| Self::check_scope(config, scope))
    }

    pub fn matched<'name>(
        config: &PathConfig,
        rule: &NameRule,
        stem: &'name str,
    ) -> Option<Vec<&'name str>> {
        let case = config.cases.get(&rule.case)?;
        let pieces = Self::split(config, case, stem)?;
        let front = Self::affixed(config, &pieces, &rule.prefix, true)?;
        let back = Self::affixed(config, &pieces, &rule.suffix, false)?;
        let core = pieces.get(front..pieces.len().checked_sub(back)?)?;
        (!core.is_empty()).then(|| core.to_vec())
    }

    pub fn pieces(text: &str) -> Vec<&str> {
        let mut pieces = Vec::with_capacity(usize::MIN);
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

    fn probe(config: &PathConfig, case: &NameCase) -> bool {
        let count = case
            .max_words
            .map_or(config.probe.len(), |most| most.min(config.probe.len()));
        let Some(words) = config.probe.get(..count) else {
            return false;
        };
        let words: Vec<&str> = words.iter().map(AsRef::as_ref).collect();
        if words.is_empty() {
            return false;
        }
        Self::render(config, case, &words)
            .and_then(|name| {
                Self::split(config, case, &name).map(|pieces| {
                    pieces
                        .iter()
                        .map(|piece| Str::lowercase(piece))
                        .eq(words.iter().map(|word| Str::from(*word)))
                })
            })
            .is_some_and(|same| same)
    }

    pub fn render(config: &PathConfig, case: &NameCase, words: &[&str]) -> Option<Str> {
        if case.pattern.is_some() || words.is_empty() {
            return None;
        }
        let mut name = StrBuf::new();
        for (index, word) in words.iter().enumerate() {
            if index > usize::MIN {
                name.push_str(&case.separator);
            }
            if Self::styled(config, &case.numbers, word) {
                name.push_str(word);
                continue;
            }
            let styles = if index == usize::MIN {
                &case.first
            } else {
                &case.rest
            };
            let style = config.styles.get(styles.first()?)?;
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
        config: &PathConfig,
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
            Self::styled(config, styles, piece) || Self::styled(config, &case.numbers, piece)
        });
        fits.then_some(pieces)
    }

    pub fn styled(config: &PathConfig, styles: &[Str], word: &str) -> bool {
        styles.iter().any(|style| {
            config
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

    pub fn words(config: &PathConfig, name: &str) -> Vec<Str> {
        config
            .word
            .find_iter(name)
            .flat_map(|(_at, run)| Self::pieces(run))
            .map(Str::lowercase)
            .collect()
    }
}
