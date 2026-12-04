use crate::infra::languages::Lexer;
use crate::infra::parsers::Parsers;
use crate::models::{ScssToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct ScssParser {
    lexer: Lexer,
}

impl ScssParser {
    pub const TOKENS: &[ScssToken] = &[
        ScssToken::Comment,
        ScssToken::Identifier,
        ScssToken::Keyword,
        ScssToken::Quoted,
    ];

    const fn kind(token: ScssToken) -> Option<SpanKind> {
        match token {
            ScssToken::Comment => Some(SpanKind::Comment),
            ScssToken::Identifier => Some(SpanKind::Name),
            ScssToken::Quoted => Some(SpanKind::Quoted),
            ScssToken::Keyword => None,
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
        Lexer::new(include_str!("../../../assets/parsers/scss.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}
