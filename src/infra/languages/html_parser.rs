use crate::infra::languages::Lexer;
use crate::infra::parsers::Parsers;
use crate::models::{HtmlToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct HtmlParser {
    lexer: Lexer,
}

impl HtmlParser {
    pub const TOKENS: &[HtmlToken] = &[
        HtmlToken::Comment,
        HtmlToken::Identifier,
        HtmlToken::Keyword,
        HtmlToken::Quoted,
    ];

    const fn kind(token: HtmlToken) -> Option<SpanKind> {
        match token {
            HtmlToken::Comment => Some(SpanKind::Comment),
            HtmlToken::Identifier => Some(SpanKind::Name),
            HtmlToken::Quoted => Some(SpanKind::Quoted),
            HtmlToken::Keyword => None,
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
        Lexer::new(include_str!("../../../assets/parsers/html.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}
