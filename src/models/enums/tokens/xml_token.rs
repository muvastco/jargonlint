#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum XmlToken {
    Comment,
    Declaration,
    Identifier,
    Keyword,
    Quoted,
    Text,
}
