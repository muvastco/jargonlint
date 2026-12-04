use crate::infra::languages::Lexer;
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
        Lexer::new(include_str!("../../../assets/parsers/yuri.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}
