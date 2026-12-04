use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{JsonToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct JsonParser {
    lexer: Lexer,
}

impl JsonParser {
    pub const TOKENS: &[JsonToken] = &[
        JsonToken::Comment,
        JsonToken::Identifier,
        JsonToken::Key,
        JsonToken::Keyword,
        JsonToken::Number,
        JsonToken::Quoted,
    ];

    const fn kind(token: JsonToken) -> Option<SpanKind> {
        match token {
            JsonToken::Comment => Some(SpanKind::Comment),
            JsonToken::Key => Some(SpanKind::Name),
            JsonToken::Quoted => Some(SpanKind::Quoted),
            JsonToken::Identifier | JsonToken::Keyword | JsonToken::Number => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/json.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for JsonParser {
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
