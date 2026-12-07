use garde::Validate;

use crate::infra::comment_target_check::CommentTargetCheck;
use crate::model::CommentConfig;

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
