use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{ObjcToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct ObjcParser {
    lexer: Lexer,
}

impl ObjcParser {
    pub const TOKENS: &[ObjcToken] = &[
        ObjcToken::Comment,
        ObjcToken::Identifier,
        ObjcToken::Keyword,
        ObjcToken::Quoted,
    ];

    const fn kind(token: ObjcToken) -> Option<SpanKind> {
        match token {
            ObjcToken::Comment => Some(SpanKind::Comment),
            ObjcToken::Identifier => Some(SpanKind::Name),
            ObjcToken::Quoted => Some(SpanKind::Quoted),
            ObjcToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/objc.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for ObjcParser {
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
