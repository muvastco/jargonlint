#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum SpanKind {
    Comment,
    Name,
    Quoted,
    Text,
}
