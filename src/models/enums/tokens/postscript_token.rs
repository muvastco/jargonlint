#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PostscriptToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
