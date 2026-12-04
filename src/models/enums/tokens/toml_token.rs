#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TomlToken {
    Comment,
    Identifier,
    Keyword,
    Number,
    Quoted,
}
