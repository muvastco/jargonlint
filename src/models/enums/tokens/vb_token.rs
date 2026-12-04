#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum VbToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
