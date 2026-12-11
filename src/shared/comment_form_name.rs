use core::fmt::{self, Display, Formatter};

use crate::model::CommentForm;

#[derive(Clone, Copy, Debug)]
pub(crate) struct CommentFormName(pub CommentForm);

impl Display for CommentFormName {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self.0 {
            CommentForm::Block => write!(f, "block"),
            CommentForm::Line => write!(f, "line"),
        }
    }
}
