use crate::infra::languages::{Lexer, OwnParser};
use crate::infra::parsers::Parsers;
use crate::models::{GitattributesToken, SpanKind, SyntaxRules};

#[derive(Debug)]
pub struct GitattributesParser {
    lexer: Lexer,
}

impl GitattributesParser {
    pub const TOKENS: &[GitattributesToken] = &[
        GitattributesToken::Comment,
        GitattributesToken::Identifier,
        GitattributesToken::Keyword,
        GitattributesToken::Pattern,
        GitattributesToken::Value,
    ];

    const fn kind(token: GitattributesToken) -> Option<SpanKind> {
        match token {
            GitattributesToken::Comment => Some(SpanKind::Comment),
            GitattributesToken::Identifier => Some(SpanKind::Name),
            GitattributesToken::Value => Some(SpanKind::Quoted),
            GitattributesToken::Keyword | GitattributesToken::Pattern => None,
        }
    }

    pub fn new() -> Option<Box<Self>> {
        Lexer::new(include_str!("../../../assets/parsers/gitattributes.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}

impl OwnParser for GitattributesParser {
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
