use core::num::NonZeroUsize;

use crate::infra::deserialization::Deserialization;
use crate::infra::lexeme::Lexeme;
use crate::infra::parsers::Parsers;
use crate::infra::scan::Scan;
use crate::models::{AppError, Pattern, Region, Set, SpanKind, Str, SyntaxRules};

#[derive(Debug)]
pub struct Lexer {
    pub braces: Option<(Str, Str)>,
    pub identifier: usize,
    pub keyword: usize,
    pub keywords: Set<Str>,
    pub kinds: Vec<Option<SpanKind>>,
    pub member: Str,
    pub regions: Vec<Region>,
    pub require: Option<Pattern>,
    pub tokens: Vec<Str>,
    pub word: Pattern,
}

impl Lexer {
    pub fn lex<'run>(&'run self, text: &'run str, rules: &'run SyntaxRules) -> Vec<Lexeme<'run>> {
        Scan::new(self, text, rules).run()
    }

    pub(crate) fn marks(
        &self,
        parsers: &Parsers,
        text: &str,
        rules: &SyntaxRules,
        marks: &mut [Option<SpanKind>],
        depth: usize,
    ) -> Option<()> {
        if let Some(require) = &self.require
            && require.find_at(text, usize::MIN).is_none()
        {
            return None;
        }
        for lexeme in self.lex(text, rules) {
            match lexeme {
                Lexeme::Token { start, end, index } => {
                    if let Some(bytes) = marks.get_mut(start..end) {
                        bytes.fill(self.kinds.get(index).copied().flatten());
                    }
                }
                Lexeme::Embed {
                    start,
                    end,
                    holes,
                    language,
                } => {
                    let mut part = String::new();
                    let mut places = Vec::new();
                    let mut from = start;
                    for (hole_start, hole_end) in holes.into_iter().chain([(end, end)]) {
                        if let Some(piece) = text.get(from..hole_start) {
                            part.push_str(piece);
                            places.extend(from..hole_start);
                        }
                        from = from.max(hole_end);
                    }
                    if let Some(next) = depth.checked_sub(NonZeroUsize::MIN.get())
                        && let Some(inner) = parsers.fetch(language, rules)
                    {
                        let mut found = vec![None; part.len()];
                        let _unused: Option<()> =
                            inner.marks(parsers, &part, rules, &mut found, next);
                        for (place, inner_mark) in places.into_iter().zip(found) {
                            if let Some(mark) = marks.get_mut(place)
                                && inner_mark.is_some()
                            {
                                *mark = inner_mark;
                            }
                        }
                    }
                }
            }
        }
        Some(())
    }

    pub fn new(language: &str, sources: &[&str]) -> AppError<Self> {
        Deserialization::lexer(language, sources)
    }
}
