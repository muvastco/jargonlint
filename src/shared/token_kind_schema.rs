use serde::{Deserialize, Deserializer};

use crate::model::{SPAN_KINDS, SpanKind};
use crate::shared::SpanKindName;
use crate::shared::choice_schema::ChoiceSchema;

pub(crate) struct TokenKindSchema(SpanKind);

impl TokenKindSchema {
    pub(crate) const fn into_kind(self) -> SpanKind {
        self.0
    }
}

impl<'de> Deserialize<'de> for TokenKindSchema {
    fn deserialize<De>(deserializer: De) -> Result<Self, De::Error>
    where
        De: Deserializer<'de>,
    {
        deserializer
            .deserialize_str(ChoiceSchema(SPAN_KINDS, SpanKindName))
            .map(Self)
    }
}
