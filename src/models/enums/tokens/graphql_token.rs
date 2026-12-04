#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GraphqlToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
