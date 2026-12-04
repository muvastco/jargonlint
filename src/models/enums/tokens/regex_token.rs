#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RegexToken {
    Identifier,
    Keyword,
    Name,
}
