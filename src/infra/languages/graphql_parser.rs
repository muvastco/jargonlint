use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{GraphqlToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct GraphqlParser {
    lexer: Lexer,
}

impl GraphqlParser {
    pub const TOKENS: &[GraphqlToken] = &[
        GraphqlToken::Comment,
        GraphqlToken::Identifier,
        GraphqlToken::Keyword,
        GraphqlToken::Quoted,
    ];

    const fn kind(token: GraphqlToken) -> Option<SpanKind> {
        match token {
            GraphqlToken::Comment => Some(SpanKind::Comment),
            GraphqlToken::Identifier => Some(SpanKind::Name),
            GraphqlToken::Quoted => Some(SpanKind::Quoted),
            GraphqlToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/graphql.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for GraphqlParser {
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
