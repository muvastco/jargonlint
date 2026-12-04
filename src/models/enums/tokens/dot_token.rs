#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DotToken {
    Comment,
    Html,
    Identifier,
    Keyword,
    Quoted,
    Tag,
}
