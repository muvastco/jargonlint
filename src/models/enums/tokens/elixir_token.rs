#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ElixirToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
