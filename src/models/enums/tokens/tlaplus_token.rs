#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TlaplusToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
