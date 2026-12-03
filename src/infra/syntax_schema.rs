use serde::Deserialize;

use crate::infra::span_kind_schema::SpanKindSchema;
use crate::models::Syntax;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SyntaxSchema {
    check: Vec<SpanKindSchema>,
    grade: Vec<SpanKindSchema>,
}

impl SyntaxSchema {
    pub(crate) fn into_syntax(self) -> Syntax {
        Syntax {
            check: self
                .check
                .into_iter()
                .map(SpanKindSchema::into_span_kind)
                .collect(),
            grade: self
                .grade
                .into_iter()
                .map(SpanKindSchema::into_span_kind)
                .collect(),
        }
    }
}
