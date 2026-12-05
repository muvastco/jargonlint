use core::any;
use core::fmt::{self, Debug, Formatter};

use std::collections::{BTreeSet, HashMap};
use std::sync::{Mutex, OnceLock};

use crate::infra::deserialization::Deserialization;
use crate::infra::parallelism::Parallelism;
use crate::models::{AppError, Lexer, RunError, Str, SyntaxRules};

pub struct Parsers {
    builtin: &'static [(&'static str, &'static str)],
    built: OnceLock<HashMap<Str, OnceLock<Option<Lexer>>>>,
    failed: Mutex<Option<RunError>>,
}

impl Parsers {
    pub fn failure(&self) -> AppError<()> {
        self.failed
            .lock()
            .ok()
            .and_then(|mut failed| failed.take())
            .map_or(Ok(()), Err)
    }

    pub fn fetch(&self, language: &str, rules: &SyntaxRules) -> Option<&Lexer> {
        let built = self.built.get_or_init(|| {
            rules
                .files
                .values()
                .chain(rules.parsers.keys())
                .chain(rules.sniff.values().flatten().map(|(_find, parser)| parser))
                .map(AsRef::as_ref)
                .chain(self.builtin.iter().map(|&(name, _text)| name))
                .map(|name| (Str::from(name), OnceLock::new()))
                .collect()
        });
        let (name, slot) = built.get_key_value(language).or_else(|| {
            let alias = rules.files.get(Str::lowercase(language).as_ref())?;
            built.get_key_value(alias.as_ref())
        })?;
        slot.get_or_init(|| {
            let own: Vec<&str> = self
                .builtin
                .iter()
                .filter(|&&(builtin, _text)| builtin == name.as_ref())
                .map(|&(_name, text)| text)
                .chain(rules.parsers.get(name).map(AsRef::as_ref))
                .collect();
            let lexer = if own.is_empty() {
                Err(RunError::NoParser {
                    language: Str::from(name.as_ref()),
                })
            } else {
                let sources: Vec<&str> =
                    rules.parser.iter().map(AsRef::as_ref).chain(own).collect();
                Deserialization::lexer(name, &sources)
            };
            match lexer {
                Ok(lexer) => Some(lexer),
                Err(error) => {
                    if let Ok(mut failed) = self.failed.lock() {
                        let _first: &mut RunError = failed.get_or_insert(error);
                    }
                    None
                }
            }
        })
        .as_ref()
    }

    pub fn fetch_all(&self, languages: BTreeSet<&str>, rules: &SyntaxRules) {
        let _built: Vec<Option<&Lexer>> =
            Parallelism::map(languages.into_iter().collect(), |language| {
                self.fetch(language, rules)
            });
    }

    pub const fn new(builtin: &'static [(&'static str, &'static str)]) -> Self {
        Self {
            builtin,
            built: OnceLock::new(),
            failed: Mutex::new(None),
        }
    }
}

impl Debug for Parsers {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_struct(any::type_name::<Self>())
            .finish_non_exhaustive()
    }
}
