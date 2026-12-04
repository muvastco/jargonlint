#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GleamToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
