#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TypstToken {
    Comment,
    Identifier,
    Keyword,
    Markup,
    Math,
    Quoted,
    Text,
}
