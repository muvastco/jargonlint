#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LuaToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
