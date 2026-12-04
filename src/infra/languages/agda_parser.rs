use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{AgdaToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct AgdaParser {
    lexer: Lexer,
}

impl AgdaParser {
    pub const TOKENS: &[AgdaToken] = &[
        AgdaToken::Comment,
        AgdaToken::Identifier,
        AgdaToken::Keyword,
        AgdaToken::Quoted,
    ];

    const fn kind(token: AgdaToken) -> Option<SpanKind> {
        match token {
            AgdaToken::Comment => Some(SpanKind::Comment),
            AgdaToken::Identifier => Some(SpanKind::Name),
            AgdaToken::Quoted => Some(SpanKind::Quoted),
            AgdaToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/agda.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for AgdaParser {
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
