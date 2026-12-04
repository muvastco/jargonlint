#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ZigToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
