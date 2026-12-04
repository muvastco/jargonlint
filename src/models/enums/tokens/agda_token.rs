#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AgdaToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
