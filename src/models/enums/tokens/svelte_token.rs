#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SvelteToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
