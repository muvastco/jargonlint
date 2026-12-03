use crate::models::SpanKind;

#[derive(Debug)]
pub struct Syntax {
    pub check: Vec<SpanKind>,
    pub grade: Vec<SpanKind>,
}
