#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FluentToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
