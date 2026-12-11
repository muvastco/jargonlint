use serde::{Deserialize, Deserializer};

use crate::model::{SpanKind, TEXT_KINDS};
use crate::shared::SpanKindName;
use crate::shared::choice_schema::ChoiceSchema;

pub(crate) struct SpanKindSchema(SpanKind);

impl SpanKindSchema {
    pub(crate) const fn into_span_kind(self) -> SpanKind {
        self.0
    }
}

impl<'de> Deserialize<'de> for SpanKindSchema {
    fn deserialize<De>(deserializer: De) -> Result<Self, De::Error>
    where
        De: Deserializer<'de>,
    {
        deserializer
            .deserialize_str(ChoiceSchema(TEXT_KINDS, SpanKindName))
            .map(Self)
    }
}
