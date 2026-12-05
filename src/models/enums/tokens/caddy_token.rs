#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CaddyToken {
    Argument,
    Comment,
    Directive,
    Identifier,
    Keyword,
    Name,
    Quoted,
}
