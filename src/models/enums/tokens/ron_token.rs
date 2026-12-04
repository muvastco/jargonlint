#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RonToken {
    Comment,
    Field,
    Identifier,
    Keyword,
    Quoted,
}
