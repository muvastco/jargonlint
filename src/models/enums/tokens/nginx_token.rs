#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NginxToken {
    Comment,
    Directive,
    Identifier,
    Keyword,
    Number,
    Quoted,
    Variable,
}
