#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ErlangToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
