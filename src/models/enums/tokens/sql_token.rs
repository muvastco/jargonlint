#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SqlToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
