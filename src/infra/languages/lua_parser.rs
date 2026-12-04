use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{LuaToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct LuaParser {
    lexer: Lexer,
}

impl LuaParser {
    pub const TOKENS: &[LuaToken] = &[
        LuaToken::Comment,
        LuaToken::Identifier,
        LuaToken::Keyword,
        LuaToken::Quoted,
    ];

    const fn kind(token: LuaToken) -> Option<SpanKind> {
        match token {
            LuaToken::Comment => Some(SpanKind::Comment),
            LuaToken::Identifier => Some(SpanKind::Name),
            LuaToken::Quoted => Some(SpanKind::Quoted),
            LuaToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/lua.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for LuaParser {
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
