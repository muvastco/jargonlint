use crate::model::CommentPlace;
use crate::shared::{Display, Formatter, fmt};

#[derive(Clone, Copy, Debug)]
pub struct CommentPlaceText<'value>(pub &'value CommentPlace);

impl Display for CommentPlaceText<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self.0 {
            CommentPlace::OwnLine => write!(f, "on its own line"),
            CommentPlace::Trailing => write!(f, "after code"),
        }
    }
}
