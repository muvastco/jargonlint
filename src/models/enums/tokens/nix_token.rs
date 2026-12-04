#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NixToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
