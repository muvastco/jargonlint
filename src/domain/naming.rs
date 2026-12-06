use crate::domain::{Casing, Tokenization};
use crate::model::{
    AppError, Config, DerivedTag, FilePath, FileRuleSet, NameFault, NameRule, NameRuleSet,
    NameScope, NameSet, PartsOfSpeech, Portability, Problem, Str, StrBuf, TextRuleSet, Traversal,
    UseKind, WordConfig,
};

#[derive(Debug)]
pub struct Naming<'config> {
    allowed: Vec<Str>,
    allowed_kinds: &'config [Str],
    checks: &'config [Portability],
    derived: Vec<(&'config Str, &'config DerivedTag)>,
    kinds: Vec<&'config Str>,
    pos: &'static PartsOfSpeech,
    root: FilePath,
    rules: &'config NameRuleSet,
    scopes: Vec<(Vec<&'config str>, &'config NameScope, Traversal)>,
    skip: Traversal,
    text: &'config TextRuleSet,
    words: &'config WordConfig,
}

impl<'config> Naming<'config> {
    fn add(&mut self, files: &FileRuleSet, set: &'config NameSet) -> AppError<()> {
        let slash = self.rules.slash.as_ref();
        let dot = self.rules.dot.as_ref();
        let mut paths: Vec<(Vec<&str>, &NameScope)> = set
            .paths
            .iter()
            .map(|(path, scope)| {
                let parts = path
                    .split(slash)
                    .filter(|part| !part.is_empty() && *part != dot)
                    .collect();
                (parts, scope)
            })
            .collect();
        paths.sort_by_key(|(parts, _scope)| usize::MAX - parts.len());
        paths.push((Vec::new(), &set.scope));
        for (parts, scope) in paths {
            let skip = Traversal::new(files, &scope.skip, &[])?;
            self.scopes.push((parts, scope, skip));
        }
        Ok(())
    }

    pub fn check(&self, path: &FilePath, folder: bool) -> Option<Problem<'static>> {
        let Some(parts) = path.parts(&self.root) else {
            return Some(Self::problem(NameFault::Utf8, None));
        };
        let (last, parents) = parts.split_last()?;
        let name: &str = last;
        let chain: Vec<&(Vec<&str>, &NameScope, Traversal)> = self
            .scopes
            .iter()
            .filter(|(prefix, _scope, _skip)| {
                prefix.len() <= parents.len()
                    && prefix
                        .iter()
                        .zip(parents)
                        .all(|(want, have)| *want == have.as_ref())
            })
            .collect();
        let named = FilePath::from(name);
        if self.skip.matches(&named)
            || chain
                .iter()
                .any(|(_prefix, _scope, skip)| skip.matches(&named))
        {
            return None;
        }
        if let Some(problem) = self.portable(&parts, name) {
            return Some(problem);
        }
        let dot = self.rules.dot.as_ref();
        let (rules, end) = if folder {
            let scope = chain
                .iter()
                .find(|(_prefix, scope, _skip)| !scope.folders.is_empty())?;
            (&scope.1.folders, <&str>::default())
        } else {
            match Self::pick(&chain, name)? {
                Ok(picked) => picked,
                Err(end) => {
                    return Some(Self::problem(
                        NameFault::Forbidden {
                            end: Str::from(end),
                        },
                        None,
                    ));
                }
            }
        };
        let stem = if end.is_empty() {
            name
        } else {
            name.get(..name.len().checked_sub(end.len() + dot.len())?)?
        };
        if stem.is_empty() {
            return None;
        }
        let sigils = chain
            .iter()
            .flat_map(|(_prefix, scope, _skip)| &scope.sigils);
        let (start, stop) = Casing::unwrap(sigils, stem)?;
        let inner = stem.get(start..stop)?;
        if let Some(problem) = self.misfits(rules, inner)?.into_iter().next() {
            return Some(problem);
        }
        let rename = self.hint(rules, inner).map(|hint| {
            let mut renamed = StrBuf::new();
            renamed.push_str(name.get(..start).map_or_else(<&str>::default, |head| head));
            renamed.push_str(&hint);
            renamed.push_str(name.get(stop..).map_or_else(<&str>::default, |tail| tail));
            renamed.take()
        });
        let mut cases = StrBuf::new();
        for (index, rule) in rules.iter().enumerate() {
            if index > usize::MIN {
                cases.push_str(&self.rules.either);
            }
            cases.push_str(&rule.case);
        }
        Some(Self::problem(
            NameFault::Case {
                cases: cases.take(),
            },
            rename,
        ))
    }

    pub fn clashes(&self, found: &[(FilePath, bool)]) -> Vec<(usize, Problem<'static>)> {
        if !self.checks.contains(&Portability::Clash) {
            return Vec::new();
        }
        let mut keyed: Vec<(Vec<Str>, Str, Str, usize)> = found
            .iter()
            .enumerate()
            .filter_map(|(index, (path, _folder))| {
                let mut parts = path.parts(&self.root)?;
                let name = parts.pop()?;
                Some((parts, Str::folded(&name), name, index))
            })
            .collect();
        keyed.sort();
        let mut clashes = Vec::new();
        for group in keyed.chunk_by(|left, right| left.0 == right.0 && left.1 == right.1) {
            for (place, (_parts, _folded, _name, index)) in group.iter().enumerate() {
                let other = if place == usize::MIN {
                    group.get(usize::from(true))
                } else {
                    group.first()
                };
                if let Some((_other_parts, _other_folded, other, _other_path)) = other {
                    let fault = NameFault::Clash {
                        other: Str::from(other.as_ref()),
                    };
                    clashes.push((*index, Self::problem(fault, None)));
                }
            }
        }
        clashes.sort();
        clashes
    }

    fn hint(&self, rules: &[NameRule], inner: &str) -> Option<Str> {
        let words = Casing::words(self.rules, inner);
        rules.iter().find_map(|rule| {
            let mut all: Vec<Str> = Vec::new();
            let starts = rule
                .prefix
                .iter()
                .any(|prefix| words.starts_with(&Casing::words(self.rules, prefix)));
            if let Some(prefix) = rule.prefix.first()
                && !starts
            {
                all.extend(Casing::words(self.rules, prefix));
            }
            all.extend(words.iter().map(|word| Str::from(word.as_ref())));
            let ends = rule
                .suffix
                .iter()
                .any(|suffix| words.ends_with(&Casing::words(self.rules, suffix)));
            if let Some(suffix) = rule.suffix.first()
                && !ends
            {
                all.extend(Casing::words(self.rules, suffix));
            }
            let all: Vec<&str> = all.iter().map(AsRef::as_ref).collect();
            let case = self.rules.cases.get(&rule.case)?;
            let hint = Casing::render(self.rules, case, &all)?;
            Casing::matched(self.rules, rule, &hint)
                .is_some_and(|core| self.misfit(rule, &core, false).is_none())
                .then_some(hint)
        })
    }

    fn is(&self, word: &str, kind: &str) -> bool {
        self.rules
            .word_kinds
            .get(kind)
            .zip(self.letters(word))
            .is_some_and(|(want, letters)| letters.chars().any(|letter| want.contains(letter)))
    }

    fn kinds(&self, word: &str) -> Vec<&'config str> {
        let rules: &'config NameRuleSet = self.rules;
        if let Some(kinds) = rules.kinds_of.get(word) {
            return kinds.iter().map(AsRef::as_ref).collect();
        }
        let derived: Vec<&'config str> = self
            .derived
            .iter()
            .copied()
            .filter(|(_kind, derived)| {
                derived
                    .is
                    .as_ref()
                    .is_none_or(|kind| self.letters(word).is_none() || self.is(word, kind))
                    && derived.ends.iter().any(|(strip, add)| {
                        word.strip_suffix(strip.as_ref()).is_some_and(|stem| {
                            let mut base = StrBuf::new();
                            base.push_str(stem);
                            base.push_str(add);
                            self.is(&base.take(), &derived.base)
                        })
                    })
            })
            .map(|(kind, _derived)| kind.as_ref())
            .collect();
        if !derived.is_empty() {
            return derived;
        }
        let tagged: Vec<&'config str> = self
            .kinds
            .iter()
            .copied()
            .filter(|kind| self.is(word, kind))
            .map(AsRef::as_ref)
            .collect();
        if !tagged.is_empty() {
            return tagged;
        }
        self.kinds
            .iter()
            .copied()
            .filter(|kind| {
                rules
                    .word_kinds
                    .get(*kind)
                    .is_some_and(|letters| letters.is_empty())
            })
            .map(AsRef::as_ref)
            .collect()
    }

    fn length(&self, parts: &[Str], name: &str) -> Option<NameFault> {
        let rules = &self.rules.portable;
        if name.len() > rules.max_name_bytes {
            return Some(NameFault::Long {
                bytes: name.len(),
                limit: rules.max_name_bytes,
            });
        }
        let slash = self.rules.slash.len();
        let bytes = parts.iter().map(|part| part.len() + slash).sum::<usize>() - slash;
        let parent = bytes.saturating_sub(name.len() + slash);
        (bytes > rules.max_path_bytes && parent <= rules.max_path_bytes).then_some(
            NameFault::LongPath {
                bytes,
                limit: rules.max_path_bytes,
            },
        )
    }

    fn letters<'word>(&'word self, word: &'word str) -> Option<&'word str> {
        let word = self.rules.short_words.get(word).map_or(word, AsRef::as_ref);
        if let Some(letters) = self.pos.letters(word) {
            return Some(letters);
        }
        self.rules.word_prefixes.iter().find_map(|prefix| {
            let rest = word.strip_prefix(prefix.as_ref())?;
            self.pos.letters(rest).filter(|_letters| !rest.is_empty())
        })
    }

    fn misfit(&self, rule: &NameRule, core: &[&str], listed: bool) -> Option<Problem<'static>> {
        let words: Vec<Str> = core
            .iter()
            .filter(|piece| {
                !self
                    .rules
                    .cases
                    .get(&rule.case)
                    .is_some_and(|case| Casing::styled(self.rules, &case.numbers, piece))
            })
            .map(|piece| Str::lowercase(piece))
            .collect();
        let last = words.len().checked_sub(usize::from(true));
        for (index, word) in words.iter().enumerate() {
            if let Some(unknown) = self.unknown(word).filter(|_unknown| listed) {
                return Some(Problem::UnknownWord {
                    word: unknown,
                    kind: UseKind::Path,
                });
            }
            let lists = [
                (rule.first.as_slice(), index == usize::MIN),
                (rule.last.as_slice(), Some(index) == last),
                (rule.each.as_slice(), true),
                (self.allowed_kinds, true),
            ];
            let wrong = self.kinds(word).into_iter().find(|kind| {
                lists.iter().any(|(list, applies)| {
                    *applies
                        && !list.is_empty()
                        && !list.iter().any(|allowed| allowed.as_ref() == *kind)
                        && !list.iter().any(|allowed| {
                            self.rules
                                .word_sets
                                .get(allowed)
                                .is_some_and(|set| set.contains(word))
                        })
                })
            });
            if let Some(kind) = wrong {
                return Some(Self::problem(
                    NameFault::Word {
                        word: Str::from(word.as_ref()),
                        kind: Str::from(kind),
                    },
                    None,
                ));
            }
        }
        None
    }

    fn misfits(&self, rules: &[NameRule], inner: &str) -> Option<Vec<Problem<'static>>> {
        let mut misfits = Vec::new();
        for rule in rules {
            if let Some(core) = Casing::matched(self.rules, rule, inner) {
                misfits.push(self.misfit(rule, &core, true)?);
            }
        }
        Some(misfits)
    }

    fn mixed(&self, name: &str) -> Option<NameFault> {
        let scripts = &self.rules.portable.scripts;
        self.rules.word.find_iter(name).find_map(|(_start, word)| {
            let letters: Vec<&str> = word
                .char_indices()
                .filter(|&(_at, ch)| ch.is_alphabetic())
                .filter_map(|(at, ch)| word.get(at..at + ch.len_utf8()))
                .collect();
            let touched = scripts
                .iter()
                .filter(|script| letters.iter().any(|letter| script.is_match(letter)))
                .count();
            let covered = scripts
                .iter()
                .any(|script| letters.iter().all(|letter| script.is_match(letter)));
            (touched > usize::from(true) && !covered).then(|| NameFault::Scripts {
                word: Str::from(word),
            })
        })
    }

    pub fn new(config: &'config Config, pos: &'static PartsOfSpeech) -> AppError<Self> {
        let names = &config.path;
        let rules = &config.rules.path;
        let files = &config.rules.files;
        let mut derived: Vec<(&Str, &DerivedTag)> = rules.derived.iter().collect();
        derived.sort_by(|left, right| left.0.cmp(right.0));
        let mut kinds: Vec<&Str> = rules.word_kinds.keys().collect();
        kinds.sort();
        let mut allowed: Vec<Str> = config
            .words
            .allowed
            .iter()
            .map(|word| Str::lowercase(word))
            .collect();
        allowed.sort();
        let mut naming = Self {
            allowed,
            allowed_kinds: &names.word_kinds,
            checks: &names.portable,
            derived,
            kinds,
            pos,
            root: FilePath::from(files.root.as_ref()),
            rules,
            scopes: Vec::new(),
            skip: Traversal::new(files, &rules.skip, &[])?,
            text: &config.rules.words,
            words: &config.words,
        };
        naming.add(files, &names.set)?;
        for preset in &names.presets {
            if let Some(set) = rules.presets.get(preset) {
                naming.add(files, set)?;
            }
        }
        Ok(naming)
    }

    fn pick<'scope, 'name>(
        chain: &[&'scope (Vec<&str>, &'scope NameScope, Traversal)],
        name: &'name str,
    ) -> Option<Result<(&'scope Vec<NameRule>, &'name str), &'name str>> {
        let path = FilePath::from(name);
        let ends: Vec<&str> = path
            .ends()
            .into_iter()
            .filter_map(|end| name.get(name.len().checked_sub(end.len())?..))
            .collect();
        for (_prefix, scope, _skip) in chain {
            for &end in &ends {
                if scope.forbid.iter().any(|forbid| forbid.as_ref() == end) {
                    return Some(Err(end));
                }
                if let Some(rules) = scope.ends.get(end) {
                    return Some(Ok((rules, end)));
                }
            }
        }
        let (_prefix, scope, _skip) = chain
            .iter()
            .find(|(_prefix, scope, _skip)| !scope.files.is_empty())?;
        let end = ends.first().map_or_else(<&str>::default, |&end| end);
        Some(Ok((&scope.files, end)))
    }

    fn portable(&self, parts: &[Str], name: &str) -> Option<Problem<'static>> {
        let rules = &self.rules.portable;
        for check in self.checks {
            let fault = match check {
                Portability::Chars => {
                    rules
                        .chars
                        .find_iter(name)
                        .next()
                        .map(|(_at, part)| NameFault::Chars {
                            part: Str::from(part),
                        })
                }
                Portability::Clash => None,
                Portability::Length => self.length(parts, name),
                Portability::Nfc => {
                    if let Some(nfc) = Str::nfc(name) {
                        return Some(Self::problem(NameFault::Nfc, Some(nfc)));
                    }
                    None
                }
                Portability::Reserved => self.reserved(name),
                Portability::Scripts => self.mixed(name),
            };
            if let Some(fault) = fault {
                return Some(Self::problem(fault, None));
            }
        }
        None
    }

    const fn problem(fault: NameFault, rename: Option<Str>) -> Problem<'static> {
        Problem::Name { fault, rename }
    }

    fn reserved(&self, name: &str) -> Option<NameFault> {
        let stem = name.split(self.rules.dot.as_ref()).next()?;
        let lower = Str::lowercase(stem);
        self.rules
            .portable
            .reserved
            .contains(&lower)
            .then(|| NameFault::Reserved {
                stem: Str::from(stem),
            })
    }

    fn unknown(&self, word: &str) -> Option<Str> {
        Tokenization::words(self.text, word).find_map(|(_col, piece)| {
            let piece = Str::lowercase(piece);
            let length = piece.chars().count();
            (length >= self.words.skip_shorter_than
                && length <= self.words.skip_longer_than
                && self
                    .allowed
                    .binary_search_by(|allowed| allowed.as_ref().cmp(&piece))
                    .is_err())
            .then_some(piece)
        })
    }
}
