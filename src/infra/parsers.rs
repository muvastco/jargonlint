use core::any;
use core::fmt::{self, Debug, Formatter};

use std::collections::{BTreeSet, HashMap};
use std::ffi::OsStr;
use std::path::Path;
use std::sync::OnceLock;

use crate::infra::parallelism::Parallelism;
use crate::infra::parser::Parser;
use crate::models::{FilePath, Span, SpanKind, Str, SyntaxRules};

#[derive(Default)]
pub struct Parsers {
    built: OnceLock<HashMap<Str, OnceLock<Option<Parser>>>>,
    oracle: bool,
}

impl Parsers {
    pub fn fetch(&self, language: &str, rules: &SyntaxRules) -> Option<&Parser> {
        let built = self.built.get_or_init(|| {
            rules
                .files
                .values()
                .map(|name| (Str::from(name.as_ref()), OnceLock::new()))
                .collect()
        });
        let (name, slot) = built.get_key_value(language).or_else(|| {
            let alias = rules.files.get(Str::lowercase(language).as_ref())?;
            built.get_key_value(alias.as_ref())
        })?;
        slot.get_or_init(|| Parser::for_language(name, rules, self.oracle))
            .as_ref()
    }

    pub fn fetch_all(&self, paths: &[FilePath], rules: &SyntaxRules) {
        let languages: BTreeSet<&str> = paths
            .iter()
            .filter_map(|path| Self::language(path, &[], rules))
            .collect();
        let _built: Vec<Option<&Parser>> =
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

    pub const fn oracle() -> Self {
        Self {
            built: OnceLock::new(),
            oracle: true,
        }
    }

    fn parser(&self, path: &FilePath, text: &str, rules: &SyntaxRules) -> Option<&Parser> {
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
