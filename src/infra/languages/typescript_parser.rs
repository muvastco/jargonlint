use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{SpanKind, SyntaxRules, TypescriptToken};

#[derive(Debug)]
pub struct TypescriptParser {
    lexer: Lexer,
}

impl TypescriptParser {
    pub const TOKENS: &[TypescriptToken] = &[
        TypescriptToken::Comment,
        TypescriptToken::Identifier,
        TypescriptToken::Keyword,
        TypescriptToken::Quoted,
    ];

    const fn kind(token: TypescriptToken) -> Option<SpanKind> {
        match token {
            TypescriptToken::Comment => Some(SpanKind::Comment),
            TypescriptToken::Identifier => Some(SpanKind::Name),
            TypescriptToken::Quoted => Some(SpanKind::Quoted),
            TypescriptToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/typescript.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for TypescriptParser {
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
