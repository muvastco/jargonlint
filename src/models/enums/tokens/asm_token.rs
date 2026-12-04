#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AsmToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
