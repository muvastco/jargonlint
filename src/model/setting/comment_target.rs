use crate::model::{CommentForm, CommentKind, CommentPlace};
use crate::shared::{Pattern, Str};

#[derive(Debug)]
pub struct CommentTarget {
    pub check: Vec<Str>,
    pub form: Vec<CommentForm>,
    pub keep: Vec<Pattern>,
    pub kind: Vec<CommentKind>,
    pub place: Vec<CommentPlace>,
    pub skip: Vec<Str>,
}
