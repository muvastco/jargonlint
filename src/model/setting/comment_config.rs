use crate::model::{CommentTarget, Pattern};

#[derive(Debug)]
pub struct CommentConfig {
    pub keep: Vec<Pattern>,
    pub strip: Vec<CommentTarget>,
}
