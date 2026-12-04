#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TsxToken {
    Attribute,
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
