#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum JqToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
