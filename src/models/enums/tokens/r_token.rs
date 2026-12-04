#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
