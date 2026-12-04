#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BashToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
