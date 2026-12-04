use crate::infra::languages::Lexer;
use crate::infra::parsers::Parsers;
use crate::models::{SpanKind, SshConfigToken, SyntaxRules};

#[derive(Debug)]
pub struct SshConfigParser {
    lexer: Lexer,
}

impl SshConfigParser {
    pub const TOKENS: &[SshConfigToken] = &[
        SshConfigToken::Command,
        SshConfigToken::Comment,
        SshConfigToken::Host,
        SshConfigToken::Identifier,
        SshConfigToken::Keyword,
        SshConfigToken::Parameter,
    ];

    const fn kind(token: SshConfigToken) -> Option<SpanKind> {
        match token {
            SshConfigToken::Command | SshConfigToken::Host => Some(SpanKind::Name),
            SshConfigToken::Comment => Some(SpanKind::Comment),
            SshConfigToken::Identifier => Some(SpanKind::Quoted),
            SshConfigToken::Keyword | SshConfigToken::Parameter => None,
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
        Lexer::new(include_str!("../../../assets/parsers/ssh-config.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}
