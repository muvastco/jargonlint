#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum VueToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
