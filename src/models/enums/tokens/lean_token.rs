#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LeanToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
