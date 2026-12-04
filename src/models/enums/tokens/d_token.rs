#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
