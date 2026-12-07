use core::fmt::{self, Display, Formatter};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum CommentPlace {
    OwnLine,
    Trailing,
}

impl Display for CommentPlace {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::OwnLine => write!(f, "on its own line"),
            Self::Trailing => write!(f, "after code"),
        }
    }
}
