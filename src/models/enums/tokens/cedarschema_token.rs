#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CedarschemaToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
