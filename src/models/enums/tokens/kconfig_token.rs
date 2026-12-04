#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum KconfigToken {
    Comment,
    Help,
    Identifier,
    Keyword,
    Quoted,
}
