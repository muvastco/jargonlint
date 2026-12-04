#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CppToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
