#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GitattributesToken {
    Comment,
    Identifier,
    Keyword,
    Pattern,
    Value,
}
