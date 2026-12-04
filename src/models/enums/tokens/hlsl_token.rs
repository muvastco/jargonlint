#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HlslToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
