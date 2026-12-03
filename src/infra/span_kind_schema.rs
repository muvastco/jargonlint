use serde::Deserialize;

use crate::models::SpanKind;

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum SpanKindSchema {
    Comment,
    Name,
    #[serde(rename = "string")]
    Quoted,
    Text,
}

impl SpanKindSchema {
    pub(crate) const fn into_span_kind(self) -> SpanKind {
        match self {
            Self::Comment => SpanKind::Comment,
            Self::Name => SpanKind::Name,
            Self::Quoted => SpanKind::Quoted,
            Self::Text => SpanKind::Text,
        }
    }
}
