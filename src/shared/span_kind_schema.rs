use serde::Deserialize;

use crate::model::SpanKind;

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum SpanKindSchema {
    Comment,
    Inline,
    Name,
    #[serde(rename = "string")]
    Quoted,
    Text,
}

impl SpanKindSchema {
    pub(crate) const fn into_span_kind(self) -> SpanKind {
        match self {
            Self::Comment => SpanKind::Comment,
            Self::Inline => SpanKind::Inline,
            Self::Name => SpanKind::Name,
            Self::Quoted => SpanKind::Quoted,
            Self::Text => SpanKind::Text,
        }
    }
}
