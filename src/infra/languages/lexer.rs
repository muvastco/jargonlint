use core::num::NonZeroUsize;

use crate::infra::deserialization::Deserialization;
use crate::infra::languages::{Lexeme, Scan};
use crate::infra::parsers::Parsers;
use crate::models::{Pattern, Region, Set, SpanKind, Str, SyntaxRules};

#[derive(Debug)]
pub struct Lexer {
    pub braces: Option<(Str, Str)>,
    pub identifier: usize,
    pub keyword: usize,
    pub keywords: Set<Str>,
    pub member: Option<Str>,
    pub regions: Vec<Region>,
    pub require: Option<Pattern>,
    pub tokens: Vec<Str>,
    pub word: Option<Pattern>,
}

impl Lexer {
    pub fn lex<'run>(&'run self, text: &'run str, rules: &'run SyntaxRules) -> Vec<Lexeme<'run>> {
        Scan::new(self, text, rules).run()
    }

    pub(crate) fn marks<Kind>(
        &self,
        parsers: &Parsers,
        text: &str,
        rules: &SyntaxRules,
        marks: &mut [Option<SpanKind>],
        depth: usize,
        kind: Kind,
    ) -> Option<()>
    where
        Kind: Fn(usize) -> Option<SpanKind>,
    {
        if let Some(require) = &self.require
            && require.find_at(text, usize::MIN).is_none()
        {
            return None;
        }
        for lexeme in self.lex(text, rules) {
            match lexeme {
                Lexeme::Token { start, end, index } => {
                    if let Some(bytes) = marks.get_mut(start..end) {
                        bytes.fill(kind(index));
                    }
                }
                Lexeme::Embed {
                    start,
                    end,
                    language,
                } => {
                    if let Some(next) = depth.checked_sub(NonZeroUsize::MIN.get())
                        && let Some(inner) = parsers.fetch(language, rules)
                        && let Some(part) = text.get(start..end)
                        && let Some(bytes) = marks.get_mut(start..end)
                    {
                        let mut found = vec![None; bytes.len()];
                        let _unused: Option<()> =
                            inner.marks(parsers, part, rules, &mut found, next);
                        for (mark, inner_mark) in bytes.iter_mut().zip(found) {
                            if inner_mark.is_some() {
                                *mark = inner_mark;
                            }
                        }
                    }
                }
            }
        }
        Some(())
    }

    pub fn new(source: &str) -> Option<Self> {
        Deserialization::lexer(source)
    }
}
