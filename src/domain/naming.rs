use crate::domain::{Casing, PosLookup, Tokenization};
use crate::model::{
    AppError, Config, FileConfig, NameFault, NameRule, NameScope, NameSet, PartsOfSpeech,
    PathConfig, Portability, Problem, UseKind, WordConfig,
};
use crate::shared::{FilePath, Map, PickTree, Str, StrBuf};

#[derive(Debug)]
pub struct Naming<'config> {
    common: Vec<Str>,
    allowed_kinds: &'config [Str],
    checks: &'config [Portability],
    kept: Map<Str, Vec<usize>>,
    here: FilePath,
    kinds: Vec<&'config Str>,
    pos: &'static PartsOfSpeech,
    presets: Vec<&'config NameSet>,
    root: FilePath,
    config: &'config PathConfig,
    scopes: Vec<(
        Vec<&'config str>,
        &'config NameScope,
        PickTree,
        Option<usize>,
    )>,
    words: &'config WordConfig,
}

impl<'config> Naming<'config> {
    fn add(
        &mut self,
        files: &FileConfig,
        set: &'config NameSet,
        owner: Option<usize>,
    ) -> AppError<()> {
        let slash = self.config.slash.as_ref();
        let dot = self.config.dot.as_ref();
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
        paths.push((Vec::with_capacity(usize::MIN), &set.scope));
        for (parts, scope) in paths {
            let skip = PickTree::new(files, &scope.skip, &[])?;
            self.scopes.push((parts, scope, skip, owner));
        }
        Ok(())
    }

    pub fn check(&self, path: &FilePath, folder: bool) -> Vec<Problem<'static>> {
        self.checks(path, folder).into_iter().flatten().collect()
    }

    fn checks(&self, path: &FilePath, folder: bool) -> Option<Vec<Problem<'static>>> {
        let Some(parts) = path.parts(&self.here, &self.root) else {
            return Some(vec![Self::problem(NameFault::Utf8, None)]);
        };
        let mut problems = Vec::with_capacity(usize::MIN);
        let Some((rules, start, stop)) = self.rules(&parts, folder, &mut problems) else {
            return Some(problems);
        };
        let name: &str = parts.last()?;
        let inner = name.get(start..stop)?;
        let misfits = self.misfits(&rules, inner)?;
        if !misfits.is_empty() {
            return Some(misfits);
        }
        let rename = self.hint(&rules, inner).map(|hint| {
            let mut renamed = StrBuf::new();
            renamed.push_str(name.get(..start).map_or_else(<&str>::default, |head| head));
            renamed.push_str(&hint);
            renamed.push_str(name.get(stop..).map_or_else(<&str>::default, |tail| tail));
            renamed.take()
        });
        let mut cases = StrBuf::new();
        for (index, rule) in rules.iter().enumerate() {
            if index > usize::MIN {
                cases.push_str(&self.config.either);
            }
            cases.push_str(&rule.case);
        }
        Some(vec![Self::problem(
            NameFault::Case {
                cases: cases.take(),
            },
            rename,
        )])
    }

    pub fn clashes(keys: Vec<Option<(Str, Str, Str)>>) -> Vec<(usize, Problem<'static>)> {
        let mut keyed: Vec<(Str, Str, Str, usize)> = keys
            .into_iter()
            .enumerate()
            .filter_map(|(index, key)| {
                let (parts, folded, name) = key?;
                Some((parts, folded, name, index))
            })
            .collect();
        keyed.sort_unstable();
        let mut clashes = Vec::with_capacity(usize::MIN);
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

    fn folders(
        &self,
        chain: &[&'config (
            Vec<&'config str>,
            &'config NameScope,
            PickTree,
            Option<usize>,
        )],
        parts: &[Str],
    ) -> Option<Vec<&'config NameRule>> {
        let key = self.key_of(parts);
        let kept = self.kept.get(&key);
        let mut seen = Vec::with_capacity(usize::MIN);
        let mut rules = Vec::with_capacity(usize::MIN);
        for (_prefix, scope, _skip, owner) in chain {
            if scope.folders.is_empty() {
                continue;
            }
            let Some(owner) = owner else {
                rules.extend(&scope.folders);
                break;
            };
            if !seen.contains(owner) && kept.is_some_and(|matches| matches.contains(owner)) {
                seen.push(*owner);
                rules.extend(&scope.folders);
            }
        }
        (!rules.is_empty()).then_some(rules)
    }

    fn hint(&self, rules: &[&NameRule], inner: &str) -> Option<Str> {
        let words = Casing::words(self.config, inner);
        rules.iter().find_map(|rule| {
            let mut all: Vec<Str> = Vec::with_capacity(usize::MIN);
            let starts = rule
                .prefix
                .iter()
                .any(|prefix| words.starts_with(&Casing::words(self.config, prefix)));
            if let Some(prefix) = rule.prefix.first()
                && !starts
            {
                all.extend(Casing::words(self.config, prefix));
            }
            all.extend(words.iter().map(|word| Str::from(word.as_ref())));
            let ends = rule
                .suffix
                .iter()
                .any(|suffix| words.ends_with(&Casing::words(self.config, suffix)));
            if let Some(suffix) = rule.suffix.first()
                && !ends
            {
                all.extend(Casing::words(self.config, suffix));
            }
            let all: Vec<&str> = all.iter().map(AsRef::as_ref).collect();
            let case = self.config.cases.get(&rule.case)?;
            let hint = Casing::render(self.config, case, &all)?;
            Casing::matched(self.config, rule, &hint)
                .is_some_and(|core| self.misfit(rule, &core, false).is_empty())
                .then_some(hint)
        })
    }

    pub fn hold(&mut self, found: &[(FilePath, bool)]) {
        let mut kept: Map<Str, Vec<usize>> = Map::with_capacity(found.len());
        for (path, folder) in found {
            if *folder {
                continue;
            }
            let ends = path.ends();
            let matches: Vec<usize> = self
                .presets
                .iter()
                .enumerate()
                .filter(|(_index, set)| {
                    set.paths
                        .iter()
                        .map(|(_path, scope)| scope)
                        .chain([&set.scope])
                        .any(|scope| ends.iter().any(|end| scope.ends.contains_key(*end)))
                })
                .map(|(index, _set)| index)
                .collect();
            if matches.is_empty() {
                continue;
            }
            let Some(mut parts) = path.parts(&self.here, &self.root) else {
                continue;
            };
            while parts.pop().is_some() && !parts.is_empty() {
                let key = self.key_of(&parts);
                let have = kept.entry(key).or_default();
                if matches.iter().all(|owner| have.contains(owner)) {
                    break;
                }
                for owner in &matches {
                    if !have.contains(owner) {
                        have.push(*owner);
                    }
                }
            }
        }
        self.kept = kept;
    }

    fn is(&self, word: &str, kind: &str) -> bool {
        self.config
            .kind_letters
            .get(kind)
            .zip(self.letters(word))
            .is_some_and(|(want, letters)| letters.chars().any(|letter| want.contains(letter)))
    }

    pub fn key(&self, path: &FilePath) -> Option<(Str, Str, Str)> {
        if !self.checks.contains(&Portability::Clash) {
            return None;
        }
        let parts = path.parts(&self.here, &self.root)?;
        let (name, parents) = parts.split_last()?;
        let slash = self.config.slash.as_ref();
        let mut parent =
            StrBuf::with_capacity(parents.iter().map(|part| part.len() + slash.len()).sum());
        for part in parents {
            parent.push_str(part);
            parent.push_str(slash);
        }
        Some((parent.take(), Str::folded(name), Str::from(name.as_ref())))
    }

    fn key_of(&self, parts: &[Str]) -> Str {
        let slash = self.config.slash.as_ref();
        let mut key =
            StrBuf::with_capacity(parts.iter().map(|part| part.len() + slash.len()).sum());
        for (index, part) in parts.iter().enumerate() {
            if index > usize::MIN {
                key.push_str(slash);
            }
            key.push_str(part);
        }
        key.take()
    }

    fn kinds(&self, word: &str) -> Vec<&'config str> {
        let names: &'config PathConfig = self.config;
        if let Some(kinds) = names.kinds_of.get(word) {
            return kinds.iter().map(AsRef::as_ref).collect();
        }
        self.kinds
            .iter()
            .copied()
            .filter(|kind| self.is(word, kind))
            .map(AsRef::as_ref)
            .collect()
    }

    fn length(&self, parts: &[Str], name: &str) -> Option<NameFault> {
        let limits = &self.config.limits;
        if name.len() > limits.max_name_bytes {
            return Some(NameFault::Long {
                bytes: name.len(),
                limit: limits.max_name_bytes,
            });
        }
        let slash = self.config.slash.len();
        let bytes = parts.iter().map(|part| part.len() + slash).sum::<usize>() - slash;
        let parent = bytes.saturating_sub(name.len() + slash);
        (bytes > limits.max_path_bytes && parent <= limits.max_path_bytes).then_some(
            NameFault::LongPath {
                bytes,
                limit: limits.max_path_bytes,
            },
        )
    }

    fn letters<'word>(&'word self, word: &'word str) -> Option<&'word str> {
        let word = self
            .config
            .short_words
            .get(word)
            .map_or(word, AsRef::as_ref);
        PosLookup(self.pos).letters(word)
    }

    fn misfit(&self, rule: &NameRule, core: &[&str], listed: bool) -> Vec<Problem<'static>> {
        let words = self.pieces(rule, core);
        let last = words.len().checked_sub(usize::from(true));
        let known = self.config.known_names.iter().any(|name| {
            self.config
                .word
                .find_iter(name)
                .map(|(_at, piece)| piece)
                .eq(words.iter().map(AsRef::as_ref))
        });
        let mut found = Vec::with_capacity(usize::MIN);
        for (index, word) in words.iter().enumerate() {
            if let Some(unknown) = self.unknown(word).filter(|_unknown| listed && !known) {
                found.push(Problem::UnknownWord {
                    word: unknown,
                    kind: UseKind::Path,
                });
                continue;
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
                            self.config
                                .word_sets
                                .get(allowed)
                                .is_some_and(|set| set.contains(word))
                        })
                })
            });
            if let Some(kind) = wrong {
                found.push(Self::problem(
                    NameFault::Word {
                        word: Str::from(word.as_ref()),
                        kind: Str::from(kind),
                    },
                    None,
                ));
                return found;
            }
        }
        found
    }

    fn misfits(&self, rules: &[&NameRule], inner: &str) -> Option<Vec<Problem<'static>>> {
        let mut first = Vec::with_capacity(usize::MIN);
        for rule in rules {
            if let Some(core) = Casing::matched(self.config, rule, inner) {
                let found = self.misfit(rule, &core, true);
                if found.is_empty() {
                    return None;
                }
                if first.is_empty() {
                    first = found;
                }
            }
        }
        Some(first)
    }

    fn mixed(&self, name: &str) -> Option<NameFault> {
        let scripts = &self.config.limits.scripts;
        self.config.word.find_iter(name).find_map(|(_start, word)| {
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

    pub fn new(
        config: &'config Config,
        pos: &'static PartsOfSpeech,
        here: FilePath,
    ) -> AppError<Self> {
        let names = &config.path;
        let files = &config.files;
        let mut kinds: Vec<&Str> = names.kind_letters.keys().collect();
        kinds.sort();
        let mut common: Vec<Str> = config
            .words
            .common
            .iter()
            .chain(&config.words.terms)
            .map(|word| Str::lowercase(word))
            .collect();
        common.sort();
        let root = FilePath(here.0.join(files.root.as_ref()));
        let mut naming = Self {
            common,
            kept: Map::with_capacity(usize::MIN),
            allowed_kinds: &names.word_kinds,
            checks: &names.portable,
            here,
            kinds,
            pos,
            presets: Vec::with_capacity(usize::MIN),
            root,
            config: names,
            scopes: Vec::with_capacity(usize::MIN),
            words: &config.words,
        };
        naming.add(files, &names.set, None)?;
        let mine = naming.scopes.len();
        for preset in &names.presets {
            if let Some(set) = names.preset.get(preset) {
                naming.add(files, set, Some(naming.presets.len()))?;
                naming.presets.push(set);
            }
        }
        if let Some(presets) = naming.scopes.get_mut(mine..) {
            presets.sort_by_key(|(parts, _scope, _skip, _owner)| usize::MAX - parts.len());
        }
        Ok(naming)
    }

    fn pick<'scope, 'name>(
        chain: &[&'scope (Vec<&str>, &'scope NameScope, PickTree, Option<usize>)],
        name: &'name str,
    ) -> Option<Result<(&'scope Vec<NameRule>, &'name str), &'name str>> {
        let path = FilePath::from(name);
        let ends: Vec<&str> = path
            .ends()
            .into_iter()
            .filter_map(|end| name.get(name.len().checked_sub(end.len())?..))
            .collect();
        for (_prefix, scope, _skip, _owner) in chain {
            for &end in &ends {
                if scope.forbid.iter().any(|forbid| forbid.as_ref() == end) {
                    return Some(Err(end));
                }
                if let Some(rules) = scope.ends.get(end) {
                    return Some(Ok((rules, end)));
                }
            }
        }
        let (_prefix, scope, _skip, _owner) = chain
            .iter()
            .find(|(_prefix, scope, _skip, _owner)| !scope.files.is_empty())?;
        let end = ends.last().map_or_else(<&str>::default, |&end| end);
        Some(Ok((&scope.files, end)))
    }

    fn pieces(&self, rule: &NameRule, core: &[&str]) -> Vec<Str> {
        core.iter()
            .filter(|piece| {
                !self
                    .config
                    .cases
                    .get(&rule.case)
                    .is_some_and(|case| Casing::styled(self.config, &case.numbers, piece))
            })
            .map(|piece| Str::lowercase(piece))
            .collect()
    }

    fn portable(&self, parts: &[Str], name: &str) -> Option<Problem<'static>> {
        let limits = &self.config.limits;
        for check in self.checks {
            let fault = match check {
                Portability::Chars => {
                    limits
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
        let stem = name.split(self.config.dot.as_ref()).next()?;
        let lower = Str::lowercase(stem);
        self.config
            .limits
            .reserved
            .contains(&lower)
            .then(|| NameFault::Reserved {
                stem: Str::from(stem),
            })
    }

    fn rules(
        &self,
        parts: &[Str],
        folder: bool,
        problems: &mut Vec<Problem<'static>>,
    ) -> Option<(Vec<&NameRule>, usize, usize)> {
        let (last, parents) = parts.split_last()?;
        let name: &str = last;
        let chain: Vec<&(Vec<&str>, &NameScope, PickTree, Option<usize>)> = self
            .scopes
            .iter()
            .filter(|(prefix, _scope, _skip, _owner)| {
                prefix.len() <= parents.len()
                    && prefix.iter().zip(parents).all(|(want, have)| {
                        *want == have.as_ref() || *want == self.config.any.as_ref()
                    })
            })
            .collect();
        let named = FilePath::from(name);
        if chain
            .iter()
            .any(|(_prefix, _scope, skip, _owner)| skip.matches(&named))
        {
            return None;
        }
        if let Some(problem) = self.portable(parts, name) {
            problems.push(problem);
            return None;
        }
        let dot = self.config.dot.as_ref();
        let (rules, end): (Vec<&NameRule>, &str) = if folder {
            (self.folders(&chain, parts)?, <&str>::default())
        } else {
            match Self::pick(&chain, name)? {
                Ok((picked, end)) => (picked.iter().collect(), end),
                Err(end) => {
                    problems.push(Self::problem(
                        NameFault::Forbidden {
                            end: Str::from(end),
                        },
                        None,
                    ));
                    return None;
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
            .flat_map(|(_prefix, scope, _skip, _owner)| &scope.sigils);
        let (start, stop) = Casing::unwrap(sigils, stem)?;
        Some((rules, start, stop))
    }

    fn unknown(&self, word: &str) -> Option<Str> {
        Tokenization::words(self.words, word).find_map(|(_col, piece)| {
            let piece = Str::lowercase(piece);
            let length = piece.chars().count();
            (length >= self.words.skip_shorter_than
                && length <= self.words.skip_longer_than
                && self
                    .common
                    .binary_search_by(|known| known.as_ref().cmp(&piece))
                    .is_err())
            .then_some(piece)
        })
    }

    pub fn words(&self, path: &FilePath, folder: bool) -> Vec<Str> {
        let Some(parts) = path.parts(&self.here, &self.root) else {
            return Vec::with_capacity(usize::MIN);
        };
        let mut problems = Vec::with_capacity(usize::MIN);
        let Some((rules, start, stop)) = self.rules(&parts, folder, &mut problems) else {
            return Vec::with_capacity(usize::MIN);
        };
        let inner = parts.last().and_then(|name| name.get(start..stop));
        rules
            .iter()
            .filter_map(|rule| {
                Some(self.pieces(rule, &Casing::matched(self.config, rule, inner?)?))
            })
            .flatten()
            .flat_map(|piece| {
                Tokenization::words(self.words, &piece)
                    .map(|(_col, word)| Str::lowercase(word))
                    .collect::<Vec<Str>>()
            })
            .collect()
    }
}
