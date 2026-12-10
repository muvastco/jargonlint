use crate::model::SpanKind;

#[derive(Debug)]
pub struct Syntax {
    pub check: Vec<SpanKind>,
    pub gap_kinds: Vec<SpanKind>,
    pub grade: Vec<SpanKind>,
    pub join: Vec<SpanKind>,
}
