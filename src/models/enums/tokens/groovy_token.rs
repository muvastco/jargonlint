#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GroovyToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
