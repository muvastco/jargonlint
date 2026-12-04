#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CssToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
