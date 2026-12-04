#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DevicetreeToken {
    Comment,
    Fixed,
    Identifier,
    Keyword,
    Name,
    Quoted,
}
