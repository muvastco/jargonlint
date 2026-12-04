use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{SpanKind, SyntaxRules, XmlToken};

#[derive(Debug)]
pub struct XmlParser {
    lexer: Lexer,
}

impl XmlParser {
    pub const TOKENS: &[XmlToken] = &[
        XmlToken::Comment,
        XmlToken::Declaration,
        XmlToken::Identifier,
        XmlToken::Keyword,
        XmlToken::Quoted,
        XmlToken::Text,
    ];

    const fn kind(token: XmlToken) -> Option<SpanKind> {
        match token {
            XmlToken::Comment => Some(SpanKind::Comment),
            XmlToken::Declaration | XmlToken::Identifier => Some(SpanKind::Name),
            XmlToken::Quoted => Some(SpanKind::Quoted),
            XmlToken::Text => Some(SpanKind::Text),
            XmlToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/xml.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for XmlParser {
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
