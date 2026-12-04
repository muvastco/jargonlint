#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OcamlToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
