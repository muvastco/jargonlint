use crate::model::{CommentToken, Map, SpanKind, Str};

#[derive(Debug)]
pub struct CommentRuleSet {
    pub keep_inside: Vec<SpanKind>,
    pub space: Str,
    pub splice: Str,
    pub tokens: Map<Str, CommentToken>,
}
