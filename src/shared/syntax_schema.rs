use serde::Deserialize;

use crate::model::Syntax;
use crate::shared::span_kind_schema::SpanKindSchema;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SyntaxSchema {
    check: Vec<SpanKindSchema>,
    gap_kinds: Vec<SpanKindSchema>,
    grade: Vec<SpanKindSchema>,
    join: Vec<SpanKindSchema>,
}

impl SyntaxSchema {
    pub(crate) fn into_syntax(self) -> Syntax {
        let kinds = |kinds: Vec<SpanKindSchema>| {
            kinds
                .into_iter()
                .map(SpanKindSchema::into_span_kind)
                .collect()
        };
        Syntax {
            check: kinds(self.check),
            gap_kinds: kinds(self.gap_kinds),
            grade: kinds(self.grade),
            join: kinds(self.join),
        }
    }
}
