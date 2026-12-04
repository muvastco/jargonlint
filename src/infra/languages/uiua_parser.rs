use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{SpanKind, SyntaxRules, UiuaToken};

#[derive(Debug)]
pub struct UiuaParser {
    lexer: Lexer,
}

impl UiuaParser {
    pub const TOKENS: &[UiuaToken] = &[
        UiuaToken::Comment,
        UiuaToken::Identifier,
        UiuaToken::Keyword,
        UiuaToken::Quoted,
    ];

    const fn kind(token: UiuaToken) -> Option<SpanKind> {
        match token {
            UiuaToken::Comment => Some(SpanKind::Comment),
            UiuaToken::Identifier => Some(SpanKind::Name),
            UiuaToken::Quoted => Some(SpanKind::Quoted),
            UiuaToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/uiua.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for UiuaParser {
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
