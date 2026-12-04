use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{JavascriptToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct JavascriptParser {
    lexer: Lexer,
}

impl JavascriptParser {
    pub const TOKENS: &[JavascriptToken] = &[
        JavascriptToken::Comment,
        JavascriptToken::Identifier,
        JavascriptToken::Keyword,
        JavascriptToken::Quoted,
    ];

    const fn kind(token: JavascriptToken) -> Option<SpanKind> {
        match token {
            JavascriptToken::Comment => Some(SpanKind::Comment),
            JavascriptToken::Identifier => Some(SpanKind::Name),
            JavascriptToken::Quoted => Some(SpanKind::Quoted),
            JavascriptToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/javascript.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for JavascriptParser {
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
