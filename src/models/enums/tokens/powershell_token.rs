#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PowershellToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
