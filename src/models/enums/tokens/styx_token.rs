#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StyxToken {
    Comment,
    Identifier,
    Item,
    Keyword,
    Quoted,
}
