#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ElmToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
