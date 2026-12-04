#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum X86asmToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
