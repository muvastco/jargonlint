use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{NginxToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct NginxParser {
    lexer: Lexer,
}

impl NginxParser {
    pub const TOKENS: &[NginxToken] = &[
        NginxToken::Comment,
        NginxToken::Directive,
        NginxToken::Identifier,
        NginxToken::Keyword,
        NginxToken::Number,
        NginxToken::Quoted,
        NginxToken::Variable,
    ];

    const fn kind(token: NginxToken) -> Option<SpanKind> {
        match token {
            NginxToken::Comment => Some(SpanKind::Comment),
            NginxToken::Directive | NginxToken::Variable => Some(SpanKind::Name),
            NginxToken::Identifier | NginxToken::Quoted => Some(SpanKind::Quoted),
            NginxToken::Keyword | NginxToken::Number => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/nginx.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for NginxParser {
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
