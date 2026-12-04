use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{ElmToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct ElmParser {
    lexer: Lexer,
}

impl ElmParser {
    pub const TOKENS: &[ElmToken] = &[
        ElmToken::Comment,
        ElmToken::Identifier,
        ElmToken::Keyword,
        ElmToken::Quoted,
    ];

    const fn kind(token: ElmToken) -> Option<SpanKind> {
        match token {
            ElmToken::Comment => Some(SpanKind::Comment),
            ElmToken::Identifier => Some(SpanKind::Name),
            ElmToken::Quoted => Some(SpanKind::Quoted),
            ElmToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/elm.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for ElmParser {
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
