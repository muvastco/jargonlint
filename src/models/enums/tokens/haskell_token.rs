#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HaskellToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
