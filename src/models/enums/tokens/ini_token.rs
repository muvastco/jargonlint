#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IniToken {
    Comment,
    Identifier,
    Keyword,
}
