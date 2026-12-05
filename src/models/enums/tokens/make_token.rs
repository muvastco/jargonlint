#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MakeToken {
    Args,
    Comment,
    Identifier,
    Keyword,
    Name,
    Quoted,
}
