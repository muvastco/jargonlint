#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CSharpToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
