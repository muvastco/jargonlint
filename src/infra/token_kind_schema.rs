use serde::Deserialize;

use crate::models::SpanKind;

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum TokenKindSchema {
    Comment,
    Name,
    None,
    #[serde(rename = "string")]
    Quoted,
    Text,
}

impl TokenKindSchema {
    pub(crate) const fn into_kind(self) -> Option<SpanKind> {
        match self {
            Self::Comment => Some(SpanKind::Comment),
            Self::Name => Some(SpanKind::Name),
            Self::None => None,
            Self::Quoted => Some(SpanKind::Quoted),
            Self::Text => Some(SpanKind::Text),
        }
    }
}
