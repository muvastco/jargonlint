#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SchemeToken {
    Comment,
    Identifier,
    Keyword,
    Name,
    Quoted,
}
