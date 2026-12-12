use crate::model::CommentKind;
use crate::shared::{Display, Formatter, fmt};

#[derive(Clone, Copy, Debug)]
pub struct CommentKindText<'value>(pub &'value CommentKind);

impl Display for CommentKindText<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self.0 {
            CommentKind::Doc => write!(f, "doc comment"),
            CommentKind::Normal => write!(f, "normal comment"),
        }
    }
}
