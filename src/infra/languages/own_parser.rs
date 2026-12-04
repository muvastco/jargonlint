use core::fmt::Debug;

use crate::infra::languages::Lexer;
use crate::infra::parsers::Parsers;
use crate::models::{SpanKind, SyntaxRules};

pub trait OwnParser: Debug + Send + Sync {
    fn lexer(&self) -> &Lexer;

    fn marks(
        &self,
        parsers: &Parsers,
        text: &str,
        rules: &SyntaxRules,
        marks: &mut [Option<SpanKind>],
        depth: usize,
    ) -> Option<()>;

    fn tokens(&self) -> usize;
}
