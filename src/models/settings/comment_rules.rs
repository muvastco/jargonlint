use std::collections::HashMap;

use crate::models::{CommentToken, SpanKind, Str};

#[derive(Debug)]
pub struct CommentRules {
    pub keep_inside: Vec<SpanKind>,
    pub space: Str,
    pub splice: Str,
    pub tokens: HashMap<Str, CommentToken>,
}
