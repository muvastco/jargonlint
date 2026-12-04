use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{SpanKind, SyntaxRules, TsxToken};

#[derive(Debug)]
pub struct TsxParser {
    lexer: Lexer,
}

impl TsxParser {
    pub const TOKENS: &[TsxToken] = &[
        TsxToken::Attribute,
        TsxToken::Comment,
        TsxToken::Identifier,
        TsxToken::Keyword,
        TsxToken::Quoted,
    ];

    const fn kind(token: TsxToken) -> Option<SpanKind> {
        match token {
            TsxToken::Attribute | TsxToken::Identifier => Some(SpanKind::Name),
            TsxToken::Comment => Some(SpanKind::Comment),
            TsxToken::Quoted => Some(SpanKind::Quoted),
            TsxToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/tsx.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for TsxParser {
    fn lexer(&self) -> &Lexer {
        &self.lexer
    }

    fn marks(
        &self,
        parsers: &Parsers,
        text: &str,
        rules: &SyntaxRules,
        marks: &mut [Option<SpanKind>],
        depth: usize,
    ) -> Option<()> {
        self.lexer
            .marks(parsers, text, rules, marks, depth, |index| {
                Self::TOKENS.get(index).copied().and_then(Self::kind)
            })
    }

    fn tokens(&self) -> usize {
        Self::TOKENS.len()
    }
}
