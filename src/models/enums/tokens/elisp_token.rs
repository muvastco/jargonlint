#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ElispToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
