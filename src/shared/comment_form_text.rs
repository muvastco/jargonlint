use core::fmt::{self, Display, Formatter};

use crate::model::CommentForm;

#[derive(Clone, Copy, Debug)]
pub struct CommentFormText<'value>(pub &'value CommentForm);

impl Display for CommentFormText<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self.0 {
            CommentForm::Block => write!(f, "block"),
            CommentForm::Line => write!(f, "line"),
        }
    }
}
