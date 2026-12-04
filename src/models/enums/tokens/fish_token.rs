#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FishToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
