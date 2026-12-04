use core::any;
use core::cmp::Reverse;
use core::fmt::{self, Debug, Formatter};
use core::num::NonZeroUsize;

use std::sync::Arc;

use arborium::GrammarStore;
use arborium::advanced::{CompiledGrammar, ParseContext};
use arborium::tree_sitter;

use crate::infra::parser::Parser;
use crate::infra::parsers::Parsers;
use crate::models::{SpanKind, Str, SyntaxRules};

pub struct ArboriumParser {
    parser: Arc<CompiledGrammar>,
}

impl ArboriumParser {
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

    pub fn clean(&self, text: &str) -> Option<bool> {
        let mut tree_parser = tree_sitter::Parser::new();
        tree_parser.set_language(self.parser.language()).ok()?;
        Some(!tree_parser.parse(text, None)?.root_node().has_error())
    }

    pub fn for_language(language: &str) -> Option<Self> {
        GrammarStore::new()
            .get(language)
            .map(|parser| Self { parser })
    }

    fn is_self(&self, other: &Parser) -> bool {
        matches!(other, Parser::Arborium(other) if Arc::ptr_eq(&self.parser, &other.parser))
    }

    pub fn marks(
        &self,
        parsers: &Parsers,
        text: &str,
        rules: &SyntaxRules,
        marks: &mut [Option<SpanKind>],
        depth: usize,
    ) -> Option<()> {
        let parser = &self.parser;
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
                    .and_then(|_next| parsers.fetch(&injection.language, rules));
                (inner, injection)
            })
            .filter(|(inner, _injection)| inner.is_none_or(|inner| !self.is_self(inner)))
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
                let kind = Self::capture_kind(&span.capture, rules)?;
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
                let _unused: Option<()> = inner.marks(parsers, part, rules, bytes, next);
            }
        }
        Some(())
    }

    pub fn nodes(&self, text: &str, words: &[(usize, usize)]) -> Option<Vec<Option<Str>>> {
        let mut tree_parser = tree_sitter::Parser::new();
        tree_parser.set_language(self.parser.language()).ok()?;
        let tree = tree_parser.parse(text, None)?;
        let root = tree.root_node();
        Some(
            words
                .iter()
                .map(|&(start, end)| {
                    root.named_descendant_for_byte_range(start, end)
                        .map(|node| Str::from(node.kind()))
                })
                .collect(),
        )
    }
}

impl Debug for ArboriumParser {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_struct(any::type_name::<Self>())
            .finish_non_exhaustive()
    }
}
