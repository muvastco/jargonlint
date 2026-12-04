use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{SpanKind, SyntaxRules, YamlToken};

#[derive(Debug)]
pub struct YamlParser {
    lexer: Lexer,
}

impl YamlParser {
    pub const TOKENS: &[YamlToken] = &[
        YamlToken::Comment,
        YamlToken::Identifier,
        YamlToken::Key,
        YamlToken::Keyword,
        YamlToken::Label,
        YamlToken::Quoted,
    ];

    const fn kind(token: YamlToken) -> Option<SpanKind> {
        match token {
            YamlToken::Comment => Some(SpanKind::Comment),
            YamlToken::Identifier | YamlToken::Quoted => Some(SpanKind::Quoted),
            YamlToken::Key | YamlToken::Label => Some(SpanKind::Name),
            YamlToken::Keyword => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/yaml.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for YamlParser {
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
