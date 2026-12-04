use crate::infra::languages::Lexer;
use crate::infra::parsers::Parsers;
use crate::models::{ScalaToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct ScalaParser {
    lexer: Lexer,
}

impl ScalaParser {
    pub const TOKENS: &[ScalaToken] = &[
        ScalaToken::Comment,
        ScalaToken::Identifier,
        ScalaToken::Keyword,
        ScalaToken::Quoted,
    ];

    const fn kind(token: ScalaToken) -> Option<SpanKind> {
        match token {
            ScalaToken::Comment => Some(SpanKind::Comment),
            ScalaToken::Identifier => Some(SpanKind::Name),
            ScalaToken::Quoted => Some(SpanKind::Quoted),
            ScalaToken::Keyword => None,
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
        Lexer::new(include_str!("../../../assets/parsers/scala.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}
