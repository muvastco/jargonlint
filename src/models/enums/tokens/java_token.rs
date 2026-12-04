#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum JavaToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
