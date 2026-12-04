#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum JuliaToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
