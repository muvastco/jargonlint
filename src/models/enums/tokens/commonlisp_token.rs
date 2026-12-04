#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CommonlispToken {
    Comment,
    Identifier,
    Keyword,
    Name,
    Quoted,
}
