use crate::domain::Casing;
use crate::models::{
    AppError, FilePath, FileRules, NameFault, NameRule, NameRules, NameScope, NameSet, Names,
    Problem, Str, StrBuf, Traversal,
};

#[derive(Debug)]
pub struct Naming<'config> {
    root: FilePath,
    rules: &'config NameRules,
    scopes: Vec<(Vec<&'config str>, &'config NameScope, Traversal)>,
}

impl<'config> Naming<'config> {
    fn add(&mut self, files: &FileRules, set: &'config NameSet) -> AppError<()> {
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
            let fixed = Traversal::new(files, &scope.fixed, &[])?;
            self.scopes.push((parts, scope, fixed));
        }
        Ok(())
    }

    pub fn check(&self, path: &FilePath, folder: bool) -> Option<Problem<'static>> {
        let parts = path.parts(&self.root)?;
        let (last, parents) = parts.split_last()?;
        let name: &str = last;
        let chain: Vec<&(Vec<&str>, &NameScope, Traversal)> = self
            .scopes
            .iter()
            .filter(|(prefix, _scope, _fixed)| {
                prefix.len() <= parents.len()
                    && prefix
                        .iter()
                        .zip(parents)
                        .all(|(want, have)| *want == have.as_ref())
            })
            .collect();
        let named = FilePath::from(name);
        if chain
            .iter()
            .any(|(_prefix, _scope, fixed)| fixed.matches(&named))
        {
            return None;
        }
        let dot = self.rules.dot.as_ref();
        let lead = if name.starts_with(dot) {
            dot.len()
        } else {
            usize::MIN
        };
        let bare = name.get(lead..)?;
        let (rules, end) = if folder {
            let scope = chain
                .iter()
                .find(|(_prefix, scope, _fixed)| !scope.folders.is_empty())?;
            (&scope.1.folders, <&str>::default())
        } else {
            match Self::pick(&chain, bare, lead)? {
                Ok(picked) => picked,
                Err(end) => {
                    return Some(Problem::Name {
                        fault: NameFault::Forbidden {
                            end: Str::from(end),
                        },
                        rename: None,
                    });
                }
            }
        };
        let stem = if end.is_empty() {
            bare
        } else {
            bare.get(..bare.len().checked_sub(end.len() + dot.len())?)?
        };
        if stem.is_empty() {
            return None;
        }
        let sigils = chain
            .iter()
            .flat_map(|(_prefix, scope, _fixed)| &scope.sigils);
        let (start, stop) = Casing::unwrap(sigils, stem)?;
        let inner = stem.get(start..stop)?;
        if rules
            .iter()
            .any(|rule| Casing::matched(self.rules, rule, inner).is_some())
        {
            return None;
        }
        let rename = self.hint(rules, inner).map(|hint| {
            let mut renamed = StrBuf::new();
            renamed.push_str(
                name.get(..lead + start)
                    .map_or_else(<&str>::default, |head| head),
            );
            renamed.push_str(&hint);
            renamed.push_str(
                name.get(lead + stop..)
                    .map_or_else(<&str>::default, |tail| tail),
            );
            renamed.take()
        });
        let mut cases = StrBuf::new();
        for (index, rule) in rules.iter().enumerate() {
            if index > usize::MIN {
                cases.push_str(&self.rules.either);
            }
            cases.push_str(&rule.case);
        }
        Some(Problem::Name {
            fault: NameFault::Case {
                cases: cases.take(),
            },
            rename,
        })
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
                .is_some()
                .then_some(hint)
        })
    }

    pub fn new(
        names: &'config Names,
        rules: &'config NameRules,
        files: &FileRules,
    ) -> AppError<Self> {
        let mut naming = Self {
            root: FilePath::from(files.root.as_ref()),
            rules,
            scopes: Vec::new(),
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
        bare: &'name str,
        lead: usize,
    ) -> Option<Result<(&'scope Vec<NameRule>, &'name str), &'name str>> {
        let path = FilePath::from(bare);
        let ends: Vec<&str> = path
            .ends()
            .into_iter()
            .filter_map(|end| bare.get(bare.len().checked_sub(end.len())?..))
            .collect();
        if lead > usize::MIN && ends.is_empty() {
            return None;
        }
        for (_prefix, scope, _fixed) in chain {
            for &end in &ends {
                if scope.forbid.iter().any(|forbid| forbid.as_ref() == end) {
                    return Some(Err(end));
                }
                if let Some(rules) = scope.ends.get(end) {
                    return Some(Ok((rules, end)));
                }
            }
            if !scope.files.is_empty() {
                let end = ends.first().map_or_else(<&str>::default, |&end| end);
                return Some(Ok((&scope.files, end)));
            }
        }
        None
    }
}
