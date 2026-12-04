use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{PowershellToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct PowershellParser {
    lexer: Lexer,
}

impl PowershellParser {
    pub const TOKENS: &[PowershellToken] = &[
        PowershellToken::Comment,
        PowershellToken::Identifier,
        PowershellToken::Keyword,
        PowershellToken::Quoted,
    ];

    const fn kind(token: PowershellToken) -> Option<SpanKind> {
        match token {
            PowershellToken::Comment => Some(SpanKind::Comment),
            PowershellToken::Identifier => Some(SpanKind::Name),
            PowershellToken::Quoted => Some(SpanKind::Quoted),
            PowershellToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/powershell.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for PowershellParser {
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
