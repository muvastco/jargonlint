#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum VimToken {
    Comment,
    Identifier,
    Keyword,
    Name,
    Quoted,
}
