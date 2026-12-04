use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{GroovyToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct GroovyParser {
    lexer: Lexer,
}

impl GroovyParser {
    pub const TOKENS: &[GroovyToken] = &[
        GroovyToken::Comment,
        GroovyToken::Identifier,
        GroovyToken::Keyword,
        GroovyToken::Quoted,
    ];

    const fn kind(token: GroovyToken) -> Option<SpanKind> {
        match token {
            GroovyToken::Comment => Some(SpanKind::Comment),
            GroovyToken::Identifier => Some(SpanKind::Name),
            GroovyToken::Quoted => Some(SpanKind::Quoted),
            GroovyToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/groovy.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for GroovyParser {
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
