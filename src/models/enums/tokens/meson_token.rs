#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MesonToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
