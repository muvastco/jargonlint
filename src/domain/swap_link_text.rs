use crate::model::SwapLink;
use crate::shared::{Display, Formatter, fmt};

#[derive(Clone, Copy, Debug)]
pub struct SwapLinkText<'value>(pub &'value SwapLink);

impl Display for SwapLinkText<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self.0 {
            SwapLink::Broader => write!(f, "broader"),
            SwapLink::Same => write!(f, "same"),
        }
    }
}
