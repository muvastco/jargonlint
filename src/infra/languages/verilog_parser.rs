use crate::infra::languages::Lexer;
use crate::infra::parsers::Parsers;
use crate::models::{SpanKind, SyntaxRules, VerilogToken};

#[derive(Debug)]
pub struct VerilogParser {
    lexer: Lexer,
}

impl VerilogParser {
    pub const TOKENS: &[VerilogToken] = &[
        VerilogToken::Comment,
        VerilogToken::Identifier,
        VerilogToken::Keyword,
        VerilogToken::Quoted,
    ];

    const fn kind(token: VerilogToken) -> Option<SpanKind> {
        match token {
            VerilogToken::Comment => Some(SpanKind::Comment),
            VerilogToken::Identifier => Some(SpanKind::Name),
            VerilogToken::Quoted => Some(SpanKind::Quoted),
            VerilogToken::Keyword => None,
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
        Lexer::new(include_str!("../../../assets/parsers/verilog.toml"))
            .map(|lexer| Box::new(Self { lexer }))
    }
}
