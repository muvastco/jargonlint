#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CapnpToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
