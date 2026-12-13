use crate::domain::{Casing, Lint, Tokenization};
use crate::model::{AppError, BranchConfig, GitFault, NameFault, Problem, RunError, UseKind};
use crate::shared::{Str, StrBuf};

#[derive(Debug)]
pub struct Branch;

impl Branch {
    pub fn check(rules: &BranchConfig, lint: &Lint, name: &str) -> Vec<Problem<'static>> {
        let parts: Vec<&str> = name.split(rules.separator.as_ref()).collect();
        let mut found = Vec::with_capacity(usize::MIN);
        let Some((first, rest)) = parts.split_first() else {
            return found;
        };
        let mut checked = parts.as_slice();
        if !rules.prefixes.is_empty() {
            if !rest.is_empty() {
                checked = rest;
            }
            if rest.is_empty() || !rules.prefixes.iter().any(|known| known.as_ref() == *first) {
                found.push(Problem::Git(GitFault::Prefix {
                    prefixes: rules
                        .prefixes
                        .iter()
                        .map(|prefix| Str::from(prefix.as_ref()))
                        .collect(),
                }));
            }
        }
        for part in checked {
            Self::part(rules, lint, name, part, &mut found);
        }
        found
    }

    pub fn check_cases(rules: &BranchConfig, lint: &Lint) -> AppError<()> {
        rules
            .cases
            .iter()
            .find(|case| !lint.config.path.cases.contains_key(*case))
            .map_or(Ok(()), |case| {
                Err(RunError::NameCase {
                    case: Str::from(case.as_ref()),
                })
            })
    }

    fn part(
        rules: &BranchConfig,
        lint: &Lint,
        name: &str,
        part: &str,
        found: &mut Vec<Problem<'static>>,
    ) {
        let paths = &lint.config.path;
        let words = Casing::words(paths, part);
        let mut cases = rules.cases.iter().filter_map(|case| paths.cases.get(case));
        if !rules.cases.is_empty() && !cases.any(|case| Casing::split(paths, case, part).is_some())
        {
            let mut listed = StrBuf::new();
            for (index, case) in rules.cases.iter().enumerate() {
                if index > usize::MIN {
                    listed.push_str(&paths.either);
                }
                listed.push_str(case);
            }
            let pieces: Vec<&str> = words.iter().map(AsRef::as_ref).collect();
            let at = Str::offset(name, part);
            let rename = rules
                .cases
                .first()
                .and_then(|case| paths.cases.get(case))
                .and_then(|case| Casing::render(paths, case, &pieces))
                .and_then(|hint| {
                    let mut renamed = StrBuf::new();
                    renamed.push_str(name.get(..at)?);
                    renamed.push_str(&hint);
                    renamed.push_str(name.get(at + part.len()..)?);
                    Some(renamed.take())
                });
            found.push(Problem::Name {
                fault: NameFault::Case {
                    cases: listed.take(),
                },
                rename,
            });
        }
        for word in &words {
            for (_col, piece) in Tokenization::words(&lint.config.words, word) {
                let piece = Str::lowercase(piece);
                let length = piece.chars().count();
                if length >= lint.config.words.skip_shorter_than
                    && length <= lint.config.words.skip_longer_than
                    && !lint.words.contains(&piece)
                {
                    found.push(Problem::UnknownWord {
                        word: piece,
                        kind: UseKind::Name,
                    });
                }
            }
        }
    }
}
