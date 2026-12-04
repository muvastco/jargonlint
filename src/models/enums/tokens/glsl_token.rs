#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GlslToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
