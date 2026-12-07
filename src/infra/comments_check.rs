use garde::Validate;

use crate::infra::comment_target_check::CommentTargetCheck;
use crate::models::Comments;

#[derive(Debug, Validate)]
pub(crate) struct CommentsCheck {
    #[garde(dive)]
    strip: Vec<CommentTargetCheck>,
}

impl CommentsCheck {
    pub(crate) fn new(comments: &Comments) -> Self {
        Self {
            strip: comments.strip.iter().map(CommentTargetCheck::new).collect(),
        }
    }
}
