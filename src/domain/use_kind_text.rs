use crate::model::UseKind;
use crate::shared::{Display, Formatter, fmt};

#[derive(Clone, Copy, Debug)]
pub struct UseKindText<'value>(pub &'value UseKind);

impl Display for UseKindText<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self.0 {
            UseKind::Name => write!(f, "name"),
            UseKind::Path => write!(f, "path"),
            UseKind::Text => write!(f, "text"),
        }
    }
}
