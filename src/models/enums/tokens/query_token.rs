#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum QueryToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
