#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TextprotoToken {
    Comment,
    Field,
    Identifier,
    Keyword,
    Quoted,
}
