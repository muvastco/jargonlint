use crate::model::{CommentTarget, CommentToken, SpanKind};
use crate::shared::{Map, Pattern, Str};

#[derive(Debug)]
pub struct CommentConfig {
    pub keep: Vec<Pattern>,
    pub strip: Vec<CommentTarget>,
    pub keep_inside: Vec<SpanKind>,
    pub space: Str,
    pub splice: Str,
    pub tokens: Map<Str, CommentToken>,
}
