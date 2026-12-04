#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HclToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
