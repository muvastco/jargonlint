use crate::models::{CommentForm, CommentKind, CommentPlace, Pattern, Str};

#[derive(Debug)]
pub struct CommentTarget {
    pub exclude: Vec<Str>,
    pub include: Vec<Str>,
    pub keep: Vec<Pattern>,
    pub place: Vec<CommentPlace>,
    pub kind: Vec<CommentKind>,
    pub form: Vec<CommentForm>,
}
