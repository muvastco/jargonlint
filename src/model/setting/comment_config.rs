use crate::model::CommentTarget;
use crate::shared::Pattern;

#[derive(Debug)]
pub struct CommentConfig {
    pub keep: Vec<Pattern>,
    pub strip: Vec<CommentTarget>,
}
