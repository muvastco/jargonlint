use crate::models::{CommentTarget, Pattern};

#[derive(Debug)]
pub struct Comments {
    pub keep: Vec<Pattern>,
    pub strip: Vec<CommentTarget>,
}
