#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum YamlToken {
    Comment,
    Identifier,
    Key,
    Keyword,
    Label,
    Quoted,
}
