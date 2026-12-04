#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum JavascriptToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
