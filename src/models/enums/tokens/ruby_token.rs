#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RubyToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
