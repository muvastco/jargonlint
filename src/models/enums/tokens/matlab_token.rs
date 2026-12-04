#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MatlabToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
