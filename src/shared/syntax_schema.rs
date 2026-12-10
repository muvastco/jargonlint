use serde::Deserialize;

use crate::model::Syntax;
use crate::shared::span_kind_schema::SpanKindSchema;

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
