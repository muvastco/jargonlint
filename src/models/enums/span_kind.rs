#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum SpanKind {
    Comment,
    Inline,
    Name,
    Quoted,
    Skip,
    Text,
}
