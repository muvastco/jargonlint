use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{CSharpToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct CSharpParser {
    lexer: Lexer,
}

impl CSharpParser {
    pub const TOKENS: &[CSharpToken] = &[
        CSharpToken::Comment,
        CSharpToken::Identifier,
        CSharpToken::Keyword,
        CSharpToken::Quoted,
    ];

    const fn kind(token: CSharpToken) -> Option<SpanKind> {
        match token {
            CSharpToken::Comment => Some(SpanKind::Comment),
            CSharpToken::Identifier => Some(SpanKind::Name),
            CSharpToken::Quoted => Some(SpanKind::Quoted),
            CSharpToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/c-sharp.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for CSharpParser {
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
