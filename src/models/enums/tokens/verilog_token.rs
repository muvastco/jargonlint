#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum VerilogToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
