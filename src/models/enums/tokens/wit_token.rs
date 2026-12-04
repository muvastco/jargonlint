#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WitToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
