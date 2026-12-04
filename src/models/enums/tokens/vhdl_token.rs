#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum VhdlToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
