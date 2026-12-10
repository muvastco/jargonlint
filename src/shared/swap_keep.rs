use core::fmt::{self, Display, Formatter};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SwapKeep {
    Name,
    NamesOnly,
    UpperCase,
}

impl Display for SwapKeep {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Name => write!(f, "a name"),
            Self::NamesOnly => write!(f, "only in names"),
            Self::UpperCase => write!(f, "always upper case"),
        }
    }
}
