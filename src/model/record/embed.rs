use crate::model::SpanKind;
use crate::shared::Str;

#[derive(Debug)]
pub struct Embed {
    pub kind: Option<SpanKind>,
    pub language: Str,
    pub places: Vec<usize>,
    pub text: Str,
}
