use crate::infra::languages::Lexer;
use crate::infra::parsers::Parsers;
use crate::models::{FishToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct FishParser {
    lexer: Lexer,
}

impl FishParser {
    pub const TOKENS: &[FishToken] = &[
        FishToken::Comment,
        FishToken::Identifier,
        FishToken::Keyword,
        FishToken::Quoted,
    ];

    const fn kind(token: FishToken) -> Option<SpanKind> {
        match token {
            FishToken::Comment => Some(SpanKind::Comment),
            FishToken::Identifier => Some(SpanKind::Name),
            FishToken::Quoted => Some(SpanKind::Quoted),
            FishToken::Keyword => None,
        }
    }

    pub const fn lexer(&self) -> &Lexer {
        &self.lexer
    }

    pub fn marks(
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

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/fish.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}
