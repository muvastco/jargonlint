use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{HaskellToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct HaskellParser {
    lexer: Lexer,
}

impl HaskellParser {
    pub const TOKENS: &[HaskellToken] = &[
        HaskellToken::Comment,
        HaskellToken::Identifier,
        HaskellToken::Keyword,
        HaskellToken::Quoted,
    ];

    const fn kind(token: HaskellToken) -> Option<SpanKind> {
        match token {
            HaskellToken::Comment => Some(SpanKind::Comment),
            HaskellToken::Identifier => Some(SpanKind::Name),
            HaskellToken::Quoted => Some(SpanKind::Quoted),
            HaskellToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/haskell.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for HaskellParser {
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
