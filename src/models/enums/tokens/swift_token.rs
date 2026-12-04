#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SwiftToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
