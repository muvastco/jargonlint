use serde::Deserialize;

use crate::model::CommentConfig;
use crate::shared::Pattern;
use crate::shared::comment_target_schema::CommentTargetSchema;
use crate::shared::pattern_schema::PatternSchema;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CommentsSchema {
    keep: Vec<PatternSchema>,
    strip: Vec<CommentTargetSchema>,
}

impl CommentsSchema {
    pub(crate) fn into_comments(self) -> CommentConfig {
        CommentConfig {
            keep: self.keep.into_iter().map(Pattern::from).collect(),
            strip: self
                .strip
                .into_iter()
                .map(CommentTargetSchema::into_comment_target)
                .collect(),
        }
    }
}
