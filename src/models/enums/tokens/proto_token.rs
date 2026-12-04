#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ProtoToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
