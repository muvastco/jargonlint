#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CmakeToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
