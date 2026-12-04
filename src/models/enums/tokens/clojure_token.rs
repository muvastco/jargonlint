#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ClojureToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
