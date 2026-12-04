use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{PhpToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct PhpParser {
    lexer: Lexer,
}

impl PhpParser {
    pub const TOKENS: &[PhpToken] = &[
        PhpToken::Comment,
        PhpToken::Identifier,
        PhpToken::Keyword,
        PhpToken::Quoted,
        PhpToken::Text,
    ];

    const fn kind(token: PhpToken) -> Option<SpanKind> {
        match token {
            PhpToken::Comment => Some(SpanKind::Comment),
            PhpToken::Identifier => Some(SpanKind::Name),
            PhpToken::Quoted => Some(SpanKind::Quoted),
            PhpToken::Text => Some(SpanKind::Text),
            PhpToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/php.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for PhpParser {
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
