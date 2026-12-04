#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum KotlinToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
