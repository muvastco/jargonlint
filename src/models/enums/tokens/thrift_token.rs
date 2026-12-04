#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ThriftToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
