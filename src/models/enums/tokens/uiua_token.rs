#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UiuaToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
