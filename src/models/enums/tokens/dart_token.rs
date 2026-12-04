#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DartToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
