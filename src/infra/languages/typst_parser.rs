use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{SpanKind, SyntaxRules, TypstToken};

#[derive(Debug)]
pub struct TypstParser {
    lexer: Lexer,
}

impl TypstParser {
    pub const TOKENS: &[TypstToken] = &[
        TypstToken::Comment,
        TypstToken::Identifier,
        TypstToken::Keyword,
        TypstToken::Markup,
        TypstToken::Math,
        TypstToken::Quoted,
        TypstToken::Text,
    ];

    const fn kind(token: TypstToken) -> Option<SpanKind> {
        match token {
            TypstToken::Comment => Some(SpanKind::Comment),
            TypstToken::Identifier | TypstToken::Markup | TypstToken::Math => Some(SpanKind::Name),
            TypstToken::Quoted => Some(SpanKind::Quoted),
            TypstToken::Text => Some(SpanKind::Text),
            TypstToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/typst.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for TypstParser {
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
