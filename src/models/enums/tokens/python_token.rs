#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PythonToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
