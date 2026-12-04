use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{MatlabToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct MatlabParser {
    lexer: Lexer,
}

impl MatlabParser {
    pub const TOKENS: &[MatlabToken] = &[
        MatlabToken::Comment,
        MatlabToken::Identifier,
        MatlabToken::Keyword,
        MatlabToken::Quoted,
    ];

    const fn kind(token: MatlabToken) -> Option<SpanKind> {
        match token {
            MatlabToken::Comment => Some(SpanKind::Comment),
            MatlabToken::Identifier => Some(SpanKind::Name),
            MatlabToken::Quoted => Some(SpanKind::Quoted),
            MatlabToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/matlab.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for MatlabParser {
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
