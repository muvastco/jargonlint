#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BatchToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
