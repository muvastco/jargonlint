#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RegoToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
