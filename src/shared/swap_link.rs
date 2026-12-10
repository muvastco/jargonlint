use core::fmt::{self, Display, Formatter};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SwapLink {
    Broader,
    Same,
}

impl Display for SwapLink {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Broader => write!(f, "broader"),
            Self::Same => write!(f, "same"),
        }
    }
}
