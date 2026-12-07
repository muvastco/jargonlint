use core::fmt::{self, Display, Formatter};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum CommentKind {
    Doc,
    Plain,
}

impl Display for CommentKind {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Doc => write!(f, "doc comment"),
            Self::Plain => write!(f, "plain comment"),
        }
    }
}
