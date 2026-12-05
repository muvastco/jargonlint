use core::any;
use core::fmt::{self, Debug, Formatter};

use std::collections::{BTreeSet, HashMap};
use std::ffi::OsStr;
use std::path::Path;
use std::sync::{Mutex, OnceLock};

use crate::infra::languages::Lexer;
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
            if own.is_empty() {
                return None;
            }
            let sources: Vec<&str> = rules.parser.iter().map(AsRef::as_ref).chain(own).collect();
            match Lexer::new(name, &sources) {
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
            .filter_map(|path| Self::language(path, &[], rules))
            .collect();
        let _built: Vec<Option<&Lexer>> =
            Parallelism::map(languages.into_iter().collect(), |language| {
                self.fetch(language, rules)
            });
    }

    pub fn language<'path>(
        path: &FilePath,
        tools: &[&str],
        rules: &'path SyntaxRules,
    ) -> Option<&'path str> {
        let name = path.0.file_name()?.to_str()?;
        [Some(name), path.0.extension().and_then(OsStr::to_str)]
            .into_iter()
            .flatten()
            .chain(tools.iter().copied())
            .find_map(|key| rules.files.get(Str::lowercase(key).as_ref()))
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
        let tools = text
            .lines()
            .next()
            .and_then(|line| line.strip_prefix(rules.shebang.as_ref()))
            .into_iter()
            .flat_map(str::split_whitespace)
            .filter_map(|word| Path::new(word).file_name()?.to_str())
            .collect::<Vec<_>>();
        Self::language(path, &tools, rules).map_or_else(
            || tools.iter().find_map(|tool| self.fetch(tool, rules)),
            |language| self.fetch(language, rules),
        )
    }

    pub fn spans(&self, path: &FilePath, text: &str, rules: &SyntaxRules) -> Vec<Span> {
        let Some(marks) = self.marks(path, text, rules) else {
            return vec![Span {
                start: usize::MIN,
                end: text.len(),
                kind: SpanKind::Text,
            }];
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
