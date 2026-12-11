use core::fmt::{self, Display, Formatter};

use crate::model::Format;

#[derive(Clone, Copy, Debug)]
pub(crate) struct FormatName(pub Format);

impl Display for FormatName {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self.0 {
            Format::Compact => write!(f, "compact"),
            Format::Stylish => write!(f, "stylish"),
            Format::Words => write!(f, "words"),
            Format::Unix => write!(f, "unix"),
        }
    }
}
