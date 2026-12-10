use garde::Validate;

use crate::model::CommentConfig;
use crate::shared::comment_target_check::CommentTargetCheck;

#[derive(Debug, Validate)]
pub(crate) struct CommentsCheck {
    #[garde(dive)]
    strip: Vec<CommentTargetCheck>,
}

impl CommentsCheck {
    pub(crate) fn new(comments: &CommentConfig) -> Self {
        Self {
            strip: comments.strip.iter().map(CommentTargetCheck::new).collect(),
        }
    }
}
