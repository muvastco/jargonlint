use core::fmt::{self, Display, Formatter};

use crate::models::Str;

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum NameFault {
    Case { cases: Str },
    Forbidden { end: Str },
}

impl Display for NameFault {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Case { cases } => write!(f, "name is not {cases}"),
            Self::Forbidden { end } => write!(f, "end \".{end}\" is not allowed here"),
        }
    }
}
