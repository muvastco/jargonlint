use serde::{Deserialize, Deserializer};

use crate::model::{FORMATS, Format};
use crate::shared::FormatName;
use crate::shared::choice_schema::ChoiceSchema;

pub(crate) struct FormatSchema(Format);

impl FormatSchema {
    pub(crate) const fn into_format(self) -> Format {
        self.0
    }
}

impl<'de> Deserialize<'de> for FormatSchema {
    fn deserialize<De>(deserializer: De) -> Result<Self, De::Error>
    where
        De: Deserializer<'de>,
    {
        deserializer
            .deserialize_str(ChoiceSchema(FORMATS, FormatName))
            .map(Self)
    }
}
