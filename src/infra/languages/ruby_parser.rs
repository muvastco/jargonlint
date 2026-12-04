use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{RubyToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct RubyParser {
    lexer: Lexer,
}

impl RubyParser {
    pub const TOKENS: &[RubyToken] = &[
        RubyToken::Comment,
        RubyToken::Identifier,
        RubyToken::Keyword,
        RubyToken::Quoted,
    ];

    const fn kind(token: RubyToken) -> Option<SpanKind> {
        match token {
            RubyToken::Comment => Some(SpanKind::Comment),
            RubyToken::Identifier => Some(SpanKind::Name),
            RubyToken::Quoted => Some(SpanKind::Quoted),
            RubyToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/ruby.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for RubyParser {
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
