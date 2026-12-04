use crate::infra::languages::Lexer;
use crate::infra::parsers::Parsers;
use crate::models::{CssToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct CssParser {
    lexer: Lexer,
}

impl CssParser {
    pub const TOKENS: &[CssToken] = &[
        CssToken::Comment,
        CssToken::Identifier,
        CssToken::Keyword,
        CssToken::Quoted,
    ];

    const fn kind(token: CssToken) -> Option<SpanKind> {
        match token {
            CssToken::Comment => Some(SpanKind::Comment),
            CssToken::Identifier => Some(SpanKind::Name),
            CssToken::Quoted => Some(SpanKind::Quoted),
            CssToken::Keyword => None,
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
        Lexer::new(include_str!("../../../assets/parsers/css.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}
