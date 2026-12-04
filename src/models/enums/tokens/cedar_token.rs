#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CedarToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
