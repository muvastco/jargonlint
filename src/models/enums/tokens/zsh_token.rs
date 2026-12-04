#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ZshToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
