use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{KotlinToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct KotlinParser {
    lexer: Lexer,
}

impl KotlinParser {
    pub const TOKENS: &[KotlinToken] = &[
        KotlinToken::Comment,
        KotlinToken::Identifier,
        KotlinToken::Keyword,
        KotlinToken::Quoted,
    ];

    const fn kind(token: KotlinToken) -> Option<SpanKind> {
        match token {
            KotlinToken::Comment => Some(SpanKind::Comment),
            KotlinToken::Identifier => Some(SpanKind::Name),
            KotlinToken::Quoted => Some(SpanKind::Quoted),
            KotlinToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/kotlin.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for KotlinParser {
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
