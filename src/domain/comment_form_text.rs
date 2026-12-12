use crate::model::CommentForm;
use crate::shared::{Display, Formatter, fmt};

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
