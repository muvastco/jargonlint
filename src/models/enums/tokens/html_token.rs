#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HtmlToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
