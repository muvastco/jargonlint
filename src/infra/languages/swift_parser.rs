use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{SpanKind, SwiftToken, SyntaxRules};

#[derive(Debug)]
pub struct SwiftParser {
    lexer: Lexer,
}

impl SwiftParser {
    pub const TOKENS: &[SwiftToken] = &[
        SwiftToken::Comment,
        SwiftToken::Identifier,
        SwiftToken::Keyword,
        SwiftToken::Quoted,
    ];

    const fn kind(token: SwiftToken) -> Option<SpanKind> {
        match token {
            SwiftToken::Comment => Some(SpanKind::Comment),
            SwiftToken::Identifier => Some(SpanKind::Name),
            SwiftToken::Quoted => Some(SpanKind::Quoted),
            SwiftToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/swift.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for SwiftParser {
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
