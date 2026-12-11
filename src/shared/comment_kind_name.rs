use core::fmt::{self, Display, Formatter};

use crate::model::CommentKind;

#[derive(Clone, Copy, Debug)]
pub(crate) struct CommentKindName(pub CommentKind);

impl Display for CommentKindName {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self.0 {
            CommentKind::Doc => write!(f, "doc"),
            CommentKind::Plain => write!(f, "{}", stringify!(plain)),
        }
    }
}
