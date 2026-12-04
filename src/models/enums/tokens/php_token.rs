#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PhpToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
    Text,
}
