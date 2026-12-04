#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ScssToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
