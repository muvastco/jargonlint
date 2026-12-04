#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SolidityToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
