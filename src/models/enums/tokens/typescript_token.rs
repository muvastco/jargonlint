#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TypescriptToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
