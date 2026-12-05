use serde::Deserialize;

use crate::models::SpanKind;

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum TokenKindSchema {
    Comment,
    Inline,
    Name,
    None,
    #[serde(rename = "string")]
    Quoted,
    Text,
}

impl TokenKindSchema {
    pub(crate) const fn into_kind(self) -> SpanKind {
        match self {
            Self::Comment => SpanKind::Comment,
            Self::Inline => SpanKind::Inline,
            Self::Name => SpanKind::Name,
            Self::None => SpanKind::Skip,
            Self::Quoted => SpanKind::Quoted,
            Self::Text => SpanKind::Text,
        }
    }
}
