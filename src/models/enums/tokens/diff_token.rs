#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DiffToken {
    Fixed,
    Identifier,
    Keyword,
    Name,
    Quoted,
}
