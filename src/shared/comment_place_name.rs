use core::fmt::{self, Display, Formatter};

use crate::model::CommentPlace;

#[derive(Clone, Copy, Debug)]
pub(crate) struct CommentPlaceName(pub CommentPlace);

impl Display for CommentPlaceName {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self.0 {
            CommentPlace::OwnLine => write!(f, "own_line"),
            CommentPlace::Trailing => write!(f, "trailing"),
        }
    }
}
