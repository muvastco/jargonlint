use crate::model::{CommentForm, CommentKind, CommentPlace};
use crate::shared::{Pattern, PickTree};

#[derive(Debug)]
pub struct StripTarget {
    pub files: PickTree,
    pub keep: Vec<Pattern>,
    pub place: Vec<CommentPlace>,
    pub kind: Vec<CommentKind>,
    pub form: Vec<CommentForm>,
}
