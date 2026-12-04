#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum YuriToken {
    Comment,
    Identifier,
    Keyword,
}
