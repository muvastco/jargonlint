use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{SpanKind, SyntaxRules, ThriftToken};

#[derive(Debug)]
pub struct ThriftParser {
    lexer: Lexer,
}

impl ThriftParser {
    pub const TOKENS: &[ThriftToken] = &[
        ThriftToken::Comment,
        ThriftToken::Identifier,
        ThriftToken::Keyword,
        ThriftToken::Quoted,
    ];

    const fn kind(token: ThriftToken) -> Option<SpanKind> {
        match token {
            ThriftToken::Comment => Some(SpanKind::Comment),
            ThriftToken::Identifier => Some(SpanKind::Name),
            ThriftToken::Quoted => Some(SpanKind::Quoted),
            ThriftToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/thrift.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for ThriftParser {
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
