#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum JustToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
