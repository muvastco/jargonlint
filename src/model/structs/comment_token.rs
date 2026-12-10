use crate::model::{CommentForm, CommentKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct CommentToken {
    pub kind: CommentKind,
    pub form: CommentForm,
    pub join: bool,
}
