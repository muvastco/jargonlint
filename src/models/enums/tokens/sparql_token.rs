#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SparqlToken {
    Comment,
    Identifier,
    Keyword,
    Quoted,
}
