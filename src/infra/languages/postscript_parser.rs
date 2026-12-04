use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{PostscriptToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct PostscriptParser {
    lexer: Lexer,
}

impl PostscriptParser {
    pub const TOKENS: &[PostscriptToken] = &[
        PostscriptToken::Comment,
        PostscriptToken::Identifier,
        PostscriptToken::Keyword,
        PostscriptToken::Quoted,
    ];

    const fn kind(token: PostscriptToken) -> Option<SpanKind> {
        match token {
            PostscriptToken::Comment => Some(SpanKind::Comment),
            PostscriptToken::Identifier => Some(SpanKind::Name),
            PostscriptToken::Quoted => Some(SpanKind::Quoted),
            PostscriptToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/postscript.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for PostscriptParser {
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
