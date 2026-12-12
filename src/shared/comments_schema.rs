use crate::model::CommentConfig;
use crate::model::CommentRuleSet;
use crate::shared::Pattern;
use crate::shared::Str;
use crate::shared::comment_target_schema::CommentTargetSchema;
use crate::shared::comment_token_schema::CommentTokenSchema;
use crate::shared::pattern_schema::PatternSchema;
use crate::shared::span_kind_schema::SpanKindSchema;
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CommentsSchema {
    keep: Vec<PatternSchema>,
    strip: Vec<CommentTargetSchema>,
    keep_inside: Vec<SpanKindSchema>,
    space: Box<str>,
    splice: Box<str>,
    tokens: HashMap<Box<str>, CommentTokenSchema>,
}

impl CommentsSchema {
    pub(crate) fn into_comments(self) -> (CommentConfig, CommentRuleSet) {
        let rules = {
            CommentRuleSet {
                keep_inside: self
                    .keep_inside
                    .into_iter()
                    .map(SpanKindSchema::into_span_kind)
                    .collect(),
                space: Str::from(self.space),
                splice: Str::from(self.splice),
                tokens: self
                    .tokens
                    .into_iter()
                    .map(|(name, token)| (Str::from(name), token.into_comment_token()))
                    .collect(),
            }
        };
        let config = {
            CommentConfig {
                keep: self.keep.into_iter().map(Pattern::from).collect(),
                strip: self
                    .strip
                    .into_iter()
                    .map(CommentTargetSchema::into_comment_target)
                    .collect(),
            }
        };
        (config, rules)
    }
}
