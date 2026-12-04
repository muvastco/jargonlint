#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ScalaToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
