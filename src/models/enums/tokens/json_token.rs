#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum JsonToken {
    Comment,
    Identifier,
    Key,
    Keyword,
    Number,
    Quoted,
}
