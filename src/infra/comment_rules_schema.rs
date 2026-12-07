use std::collections::HashMap;

use serde::Deserialize;

use crate::infra::comment_token_schema::CommentTokenSchema;
use crate::infra::span_kind_schema::SpanKindSchema;
use crate::model::{CommentRuleSet, Str};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CommentRulesSchema {
    keep_inside: Vec<SpanKindSchema>,
    space: Box<str>,
    splice: Box<str>,
    tokens: HashMap<Box<str>, CommentTokenSchema>,
}

impl CommentRulesSchema {
    pub(crate) fn into_comment_rules(self) -> CommentRuleSet {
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
    }
}
