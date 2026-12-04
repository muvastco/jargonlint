use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{CommonlispToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct CommonlispParser {
    lexer: Lexer,
}

impl CommonlispParser {
    pub const TOKENS: &[CommonlispToken] = &[
        CommonlispToken::Comment,
        CommonlispToken::Identifier,
        CommonlispToken::Keyword,
        CommonlispToken::Name,
        CommonlispToken::Quoted,
    ];

    const fn kind(token: CommonlispToken) -> Option<SpanKind> {
        match token {
            CommonlispToken::Comment => Some(SpanKind::Comment),
            CommonlispToken::Identifier | CommonlispToken::Name => Some(SpanKind::Name),
            CommonlispToken::Quoted => Some(SpanKind::Quoted),
            CommonlispToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/commonlisp.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for CommonlispParser {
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
