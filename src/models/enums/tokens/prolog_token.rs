#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PrologToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
