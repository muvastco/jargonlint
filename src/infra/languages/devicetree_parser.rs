use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{DevicetreeToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct DevicetreeParser {
    lexer: Lexer,
}

impl DevicetreeParser {
    pub const TOKENS: &[DevicetreeToken] = &[
        DevicetreeToken::Comment,
        DevicetreeToken::Fixed,
        DevicetreeToken::Identifier,
        DevicetreeToken::Keyword,
        DevicetreeToken::Name,
        DevicetreeToken::Quoted,
    ];

    const fn kind(token: DevicetreeToken) -> Option<SpanKind> {
        match token {
            DevicetreeToken::Comment => Some(SpanKind::Comment),
            DevicetreeToken::Identifier | DevicetreeToken::Name => Some(SpanKind::Name),
            DevicetreeToken::Quoted => Some(SpanKind::Quoted),
            DevicetreeToken::Fixed | DevicetreeToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/devicetree.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for DevicetreeParser {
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
