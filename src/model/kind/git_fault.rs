use crate::shared::Str;

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum GitFault {
    Description { pattern: Str },
    Form,
    Gap,
    Long { chars: usize, limit: usize },
    NoScope,
    Prefix { prefixes: Vec<Str> },
    Scope { scope: Str, scopes: Vec<Str> },
    ScopeForm { scope: Str, pattern: Str },
    Type { name: Str, types: Vec<Str> },
}
