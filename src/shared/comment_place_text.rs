use core::fmt::{self, Display, Formatter};

use crate::model::CommentPlace;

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
