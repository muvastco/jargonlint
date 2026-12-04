#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ObjcToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
