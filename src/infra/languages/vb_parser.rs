use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{SpanKind, SyntaxRules, VbToken};

#[derive(Debug)]
pub struct VbParser {
    lexer: Lexer,
}

impl VbParser {
    pub const TOKENS: &[VbToken] = &[
        VbToken::Comment,
        VbToken::Identifier,
        VbToken::Keyword,
        VbToken::Quoted,
    ];

    const fn kind(token: VbToken) -> Option<SpanKind> {
        match token {
            VbToken::Comment => Some(SpanKind::Comment),
            VbToken::Identifier => Some(SpanKind::Name),
            VbToken::Quoted => Some(SpanKind::Quoted),
            VbToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/vb.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for VbParser {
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
