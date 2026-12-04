use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{ProtoToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct ProtoParser {
    lexer: Lexer,
}

impl ProtoParser {
    pub const TOKENS: &[ProtoToken] = &[
        ProtoToken::Comment,
        ProtoToken::Identifier,
        ProtoToken::Keyword,
        ProtoToken::Quoted,
    ];

    const fn kind(token: ProtoToken) -> Option<SpanKind> {
        match token {
            ProtoToken::Comment => Some(SpanKind::Comment),
            ProtoToken::Identifier => Some(SpanKind::Name),
            ProtoToken::Quoted => Some(SpanKind::Quoted),
            ProtoToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/proto.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for ProtoParser {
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
