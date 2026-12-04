#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AwkToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
