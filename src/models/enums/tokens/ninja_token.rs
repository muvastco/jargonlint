#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NinjaToken {
    Comment,
    Escape,
    Identifier,
    Keyword,
    Name,
}
