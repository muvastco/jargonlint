#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
