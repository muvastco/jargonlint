use crate::model::SwapKeep;
use crate::shared::{Display, Formatter, fmt};

#[derive(Clone, Copy, Debug)]
pub struct SwapKeepText<'value>(pub &'value SwapKeep);

impl Display for SwapKeepText<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self.0 {
            SwapKeep::Name => write!(f, "a name"),
            SwapKeep::NamesOnly => write!(f, "only in names"),
            SwapKeep::UpperCase => write!(f, "always upper case"),
        }
    }
}
