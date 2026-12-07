use std::collections::HashMap;

use crate::model::{CommentToken, SpanKind, Str};

#[derive(Debug)]
pub struct CommentRuleSet {
    pub keep_inside: Vec<SpanKind>,
    pub space: Str,
    pub splice: Str,
    pub tokens: HashMap<Str, CommentToken>,
}
