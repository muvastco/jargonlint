#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AdaToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
