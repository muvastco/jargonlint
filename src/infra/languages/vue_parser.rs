use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{SpanKind, SyntaxRules, VueToken};

#[derive(Debug)]
pub struct VueParser {
    lexer: Lexer,
}

impl VueParser {
    pub const TOKENS: &[VueToken] = &[
        VueToken::Comment,
        VueToken::Identifier,
        VueToken::Keyword,
        VueToken::Quoted,
    ];

    const fn kind(token: VueToken) -> Option<SpanKind> {
        match token {
            VueToken::Comment => Some(SpanKind::Comment),
            VueToken::Identifier => Some(SpanKind::Name),
            VueToken::Quoted => Some(SpanKind::Quoted),
            VueToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/vue.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for VueParser {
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
