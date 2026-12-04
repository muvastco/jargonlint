#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IdrisToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
