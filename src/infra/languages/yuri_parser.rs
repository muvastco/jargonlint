use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{SpanKind, SyntaxRules, YuriToken};

#[derive(Debug)]
pub struct YuriParser {
    lexer: Lexer,
}

impl YuriParser {
    pub const TOKENS: &[YuriToken] = &[
        YuriToken::Comment,
        YuriToken::Identifier,
        YuriToken::Keyword,
    ];

    const fn kind(token: YuriToken) -> Option<SpanKind> {
        match token {
            YuriToken::Comment => Some(SpanKind::Comment),
            YuriToken::Identifier => Some(SpanKind::Name),
            YuriToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/yuri.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for YuriParser {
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
