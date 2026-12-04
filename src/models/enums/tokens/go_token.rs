#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GoToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
