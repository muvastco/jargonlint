use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{HclToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct HclParser {
    lexer: Lexer,
}

impl HclParser {
    pub const TOKENS: &[HclToken] = &[
        HclToken::Comment,
        HclToken::Identifier,
        HclToken::Keyword,
        HclToken::Quoted,
    ];

    const fn kind(token: HclToken) -> Option<SpanKind> {
        match token {
            HclToken::Comment => Some(SpanKind::Comment),
            HclToken::Identifier => Some(SpanKind::Name),
            HclToken::Quoted => Some(SpanKind::Quoted),
            HclToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/hcl.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for HclParser {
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
