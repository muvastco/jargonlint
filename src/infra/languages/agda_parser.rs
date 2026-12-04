use crate::infra::languages::Lexer;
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
        Lexer::new(include_str!("../../../assets/parsers/agda.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}
