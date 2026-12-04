#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum KdlToken {
    Comment,
    Identifier,
    Keyword,
    Number,
    Quoted,
}
