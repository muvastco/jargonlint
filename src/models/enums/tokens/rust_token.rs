#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RustToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
