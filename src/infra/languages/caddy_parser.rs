use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{CaddyToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct CaddyParser {
    lexer: Lexer,
}

impl CaddyParser {
    pub const TOKENS: &[CaddyToken] = &[
        CaddyToken::Argument,
        CaddyToken::Comment,
        CaddyToken::Directive,
        CaddyToken::Identifier,
        CaddyToken::Keyword,
        CaddyToken::Name,
        CaddyToken::Quoted,
    ];

    const fn kind(token: CaddyToken) -> Option<SpanKind> {
        match token {
            CaddyToken::Comment => Some(SpanKind::Comment),
            CaddyToken::Argument | CaddyToken::Identifier | CaddyToken::Quoted => {
                Some(SpanKind::Quoted)
            }
            CaddyToken::Name => Some(SpanKind::Name),
            CaddyToken::Directive | CaddyToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/caddy.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for CaddyParser {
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
