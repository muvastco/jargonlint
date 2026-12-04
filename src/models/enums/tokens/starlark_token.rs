#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StarlarkToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
