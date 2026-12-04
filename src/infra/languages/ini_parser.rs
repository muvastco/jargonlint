use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{IniToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct IniParser {
    lexer: Lexer,
}

impl IniParser {
    pub const TOKENS: &[IniToken] = &[IniToken::Comment, IniToken::Identifier, IniToken::Keyword];

    const fn kind(token: IniToken) -> Option<SpanKind> {
        match token {
            IniToken::Comment => Some(SpanKind::Comment),
            IniToken::Identifier => Some(SpanKind::Name),
            IniToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/ini.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for IniParser {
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
