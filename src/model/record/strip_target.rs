use crate::model::{CommentForm, CommentKind, CommentPlace};
use crate::shared::{Pattern, Traversal};

#[derive(Debug)]
pub struct StripTarget {
    pub files: Traversal,
    pub keep: Vec<Pattern>,
    pub place: Vec<CommentPlace>,
    pub kind: Vec<CommentKind>,
    pub form: Vec<CommentForm>,
}
