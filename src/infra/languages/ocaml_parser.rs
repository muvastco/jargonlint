use crate::infra::languages::Lexer;
use crate::infra::parsers::Parsers;
use crate::models::{OcamlToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct OcamlParser {
    lexer: Lexer,
}

impl OcamlParser {
    pub const TOKENS: &[OcamlToken] = &[
        OcamlToken::Comment,
        OcamlToken::Identifier,
        OcamlToken::Keyword,
        OcamlToken::Quoted,
    ];

    const fn kind(token: OcamlToken) -> Option<SpanKind> {
        match token {
            OcamlToken::Comment => Some(SpanKind::Comment),
            OcamlToken::Identifier => Some(SpanKind::Name),
            OcamlToken::Quoted => Some(SpanKind::Quoted),
            OcamlToken::Keyword => None,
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
        Lexer::new(include_str!("../../../assets/parsers/ocaml.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}
