#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Jinja2Token {
    Comment,
    Identifier,
    Keyword,
    Quoted,
    Text,
}
