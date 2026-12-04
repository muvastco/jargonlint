#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RescriptToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
