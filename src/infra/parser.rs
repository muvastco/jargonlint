use core::any;
use core::cmp::Reverse;
use core::fmt::{self, Debug, Formatter};
use core::num::NonZeroUsize;
use core::ptr;

use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::path::Path;
use std::sync::{Arc, Mutex};

use arborium::GrammarStore;
use arborium::advanced::{CompiledGrammar, ParseContext};
use arborium::tree_sitter;

use crate::infra::parallelism::Parallelism;
use crate::models::{FilePath, Span, SpanKind, Str, SyntaxRules};

pub struct Parser {
    lock: Mutex<()>,
    store: GrammarStore,
}

impl Parser {
    fn fetch(&self, language: &str) -> Option<Arc<CompiledGrammar>> {
        let _locked = self.lock.lock().ok()?;
        self.store.get(language)
    }

    pub fn fetch_all(&self, paths: &[FilePath], rules: &SyntaxRules) {
        let languages: BTreeSet<&str> = paths
            .iter()
            .filter_map(|path| language(path, &[], rules))
            .collect();
        let _compiled: Vec<Option<Arc<CompiledGrammar>>> =
            Parallelism::map(languages.into_iter().collect(), |language| {
                self.store.get(language)
            });
    }

    fn mark(
        &self,
        parser: &CompiledGrammar,
        text: &str,
        rules: &SyntaxRules,
        marks: &mut [Option<SpanKind>],
        depth: usize,
    ) -> Option<()> {
        let mut context = ParseContext::for_grammar(parser).ok()?;
        let result = parser.parse(&mut context, text);
        if result.spans.is_empty() && result.injections.is_empty() {
            return None;
        }
        let injections: Vec<_> = result
            .injections
            .into_iter()
            .map(|injection| {
                let inner = depth
                    .checked_sub(NonZeroUsize::MIN.get())
                    .and_then(|_next| self.fetch(&injection.language));
                (inner, injection)
            })
            .filter(|(inner, _injection)| {
                inner
                    .as_ref()
                    .is_none_or(|inner| !ptr::eq(&raw const **inner, parser))
            })
            .collect();
        let mut seen = vec![false; text.len()];
        for (_inner, injection) in &injections {
            if let (Ok(start), Ok(end)) = (
                usize::try_from(injection.start),
                usize::try_from(injection.end),
            ) && let Some(bytes) = seen.get_mut(start..end)
            {
                bytes.fill(true);
            }
        }
        let mut found: Vec<(usize, usize, u32, SpanKind)> = result
            .spans
            .into_iter()
            .filter_map(|span| {
                let start = usize::try_from(span.start).ok()?;
                let end = usize::try_from(span.end).ok()?;
                seen.get_mut(start..end)?.fill(true);
                let kind = capture_kind(&span.capture, rules)?;
                Some((start, end, span.pattern_index, kind))
            })
            .collect();
        found.sort_by_key(|&(start, end, pattern, kind)| {
            (
                start,
                Reverse(end),
                kind == SpanKind::Name,
                kind == SpanKind::Quoted,
                Reverse(pattern),
            )
        });
        for (start, end, _, kind) in found {
            if let Some(bytes) = marks.get_mut(start..end) {
                bytes.fill(Some(kind));
            }
        }
        let mut tree_parser = tree_sitter::Parser::new();
        tree_parser.set_language(parser.language()).ok()?;
        let tree = tree_parser.parse(text, None)?;
        let mut cursor = tree.walk();
        'walk: loop {
            let node = cursor.node();
            if node.is_named()
                && node.child_count() == usize::MIN
                && seen
                    .get(node.byte_range())
                    .is_some_and(|bytes| !bytes.contains(&true))
                && let Some(bytes) = marks.get_mut(node.byte_range())
            {
                bytes.fill(Some(SpanKind::Name));
            }
            if cursor.goto_first_child() {
                continue;
            }
            while !cursor.goto_next_sibling() {
                if !cursor.goto_parent() {
                    break 'walk;
                }
            }
        }
        for (inner, injection) in injections {
            let Some(next) = depth.checked_sub(NonZeroUsize::MIN.get()) else {
                break;
            };
            let start = usize::try_from(injection.start).ok()?;
            let end = usize::try_from(injection.end).ok()?;
            if let Some(inner) = inner
                && let Some(part) = text.get(start..end)
                && let Some(bytes) = marks.get_mut(start..end)
            {
                let _unused: Option<()> = self.mark(&inner, part, rules, bytes, next);
            }
        }
        Some(())
    }

    fn marks(
        &self,
        path: &FilePath,
        text: &str,
        rules: &SyntaxRules,
    ) -> Option<Vec<Option<SpanKind>>> {
        let parser = self.parser(path, text, rules)?;
        let mut marks = vec![None; text.len()];
        self.mark(&parser, text, rules, &mut marks, rules.depth)?;
        Some(marks)
    }

    fn parser(
        &self,
        path: &FilePath,
        text: &str,
        rules: &SyntaxRules,
    ) -> Option<Arc<CompiledGrammar>> {
        let tools = text
            .lines()
            .next()
            .and_then(|line| line.strip_prefix(rules.shebang.as_ref()))
            .into_iter()
            .flat_map(str::split_whitespace)
            .filter_map(|word| Path::new(word).file_name()?.to_str())
            .collect::<Vec<_>>();
        language(path, &tools, rules).map_or_else(
            || tools.iter().find_map(|tool| self.fetch(tool)),
            |language| self.fetch(language),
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

impl Debug for Parser {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_struct(any::type_name::<Self>())
            .finish_non_exhaustive()
    }
}

impl Default for Parser {
    fn default() -> Self {
        Self {
            lock: Mutex::default(),
            store: GrammarStore::new(),
        }
    }
}

fn capture_kind(capture: &str, rules: &SyntaxRules) -> Option<SpanKind> {
    let mut name = capture;
    loop {
        if rules.ignore.iter().any(|skip| skip.as_ref() == name) {
            return None;
        }
        if let Some(&kind) = rules.captures.get(name) {
            return Some(kind);
        }
        name = name.rsplit_once(rules.split)?.0;
    }
}

fn language<'path>(
    path: &'path FilePath,
    tools: &[&'path str],
    rules: &'path SyntaxRules,
) -> Option<&'path str> {
    let name = path.0.file_name()?.to_str()?;
    [Some(name), path.0.extension().and_then(OsStr::to_str)]
        .into_iter()
        .flatten()
        .chain(tools.iter().copied())
        .find_map(|key| rules.files.get(key))
        .map(AsRef::as_ref)
        .or_else(|| arborium::detect_language(name))
}
