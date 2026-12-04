#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OdinToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
