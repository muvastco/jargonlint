use core::any;
use core::fmt::{self, Debug, Formatter};

use std::collections::{BTreeSet, HashMap};
use std::ffi::OsStr;
use std::path::Path;
use std::sync::{Mutex, OnceLock};

use crate::infra::lexer::Lexer;
use crate::infra::parallelism::Parallelism;
use crate::models::{AppError, FilePath, RunError, Span, SpanKind, Str, SyntaxRules};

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
                Lexer::new(name, &sources)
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

    pub fn fetch_all(&self, paths: &[FilePath], rules: &SyntaxRules) {
        let languages: BTreeSet<&str> = paths
            .iter()
            .filter_map(|path| Self::language(path, <&str>::default(), rules))
            .collect();
        let _built: Vec<Option<&Lexer>> =
            Parallelism::map(languages.into_iter().collect(), |language| {
                self.fetch(language, rules)
            });
    }

    pub fn language<'path>(
        path: &FilePath,
        text: &str,
        rules: &'path SyntaxRules,
    ) -> Option<&'path str> {
        let tools = text
            .lines()
            .next()
            .and_then(|line| line.strip_prefix(rules.shebang.as_ref()))
            .into_iter()
            .flat_map(str::split_whitespace)
            .filter_map(|word| Path::new(word).file_name()?.to_str());
        [
            path.0.file_name().and_then(OsStr::to_str),
            path.0.extension().and_then(OsStr::to_str),
        ]
        .into_iter()
        .flatten()
        .chain(tools)
        .chain([rules.default.as_ref()])
        .find_map(|key| {
            let key = Str::lowercase(key);
            rules
                .sniff
                .get(key.as_ref())
                .and_then(|tests| {
                    tests
                        .iter()
                        .find(|(find, _parser)| find.find_at(text, usize::MIN).is_some())
                })
                .map(|(_find, parser)| parser)
                .or_else(|| rules.files.get(key.as_ref()))
        })
        .map(AsRef::as_ref)
    }

    fn marks(
        &self,
        path: &FilePath,
        text: &str,
        rules: &SyntaxRules,
    ) -> Option<Vec<Option<SpanKind>>> {
        let parser = self.parser(path, text, rules)?;
        let mut marks = vec![None; text.len()];
        parser.marks(self, text, rules, &mut marks, rules.depth)?;
        Some(marks)
    }

    pub const fn new(builtin: &'static [(&'static str, &'static str)]) -> Self {
        Self {
            builtin,
            built: OnceLock::new(),
            failed: Mutex::new(None),
        }
    }

    fn parser(&self, path: &FilePath, text: &str, rules: &SyntaxRules) -> Option<&Lexer> {
        let language = Self::language(path, text, rules)?;
        self.fetch(language, rules)
    }

    pub fn spans(&self, path: &FilePath, text: &str, rules: &SyntaxRules) -> Vec<Span> {
        let Some(marks) = self.marks(path, text, rules) else {
            return Vec::new();
        };
        let mut spans: Vec<Span> = Vec::new();
        let mut at = usize::MIN;
        for run in marks.chunk_by(|left, right| left == right) {
            let (start, end) = (at, at + run.len());
            at = end;
            let Some(&Some(kind)) = run.first() else {
                continue;
            };
            match spans.last_mut() {
                Some(last)
                    if last.kind == kind
                        && text
                            .get(last.end..start)
                            .is_some_and(|gap| gap.trim().is_empty()) =>
                {
                    last.end = end;
                }
                _ => spans.push(Span { start, end, kind }),
            }
        }
        for span in &mut spans {
            if span.kind == SpanKind::Quoted
                && let Some(quoted) = text.get(span.start..span.end)
            {
                let inner = quoted.trim_matches(|ch: char| ch.is_ascii_punctuation());
                span.start += Str::offset(quoted, inner);
                span.end = span.start + inner.len();
            }
        }
        spans.retain(|span| span.start < span.end);
        spans
    }
}

impl Debug for Parsers {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_struct(any::type_name::<Self>())
            .finish_non_exhaustive()
    }
}
