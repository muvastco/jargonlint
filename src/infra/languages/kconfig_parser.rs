use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{KconfigToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct KconfigParser {
    lexer: Lexer,
}

impl KconfigParser {
    pub const TOKENS: &[KconfigToken] = &[
        KconfigToken::Comment,
        KconfigToken::Help,
        KconfigToken::Identifier,
        KconfigToken::Keyword,
        KconfigToken::Quoted,
    ];

    const fn kind(token: KconfigToken) -> Option<SpanKind> {
        match token {
            KconfigToken::Comment => Some(SpanKind::Comment),
            KconfigToken::Help | KconfigToken::Quoted => Some(SpanKind::Quoted),
            KconfigToken::Identifier => Some(SpanKind::Name),
            KconfigToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/kconfig.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for KconfigParser {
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
