#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AsciidocToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
    Text,
}
