use crate::models::{Comment, CommentPlace};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cut {
    pub comment: Comment,
    pub place: CommentPlace,
}
