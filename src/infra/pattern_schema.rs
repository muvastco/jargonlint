use serde::de::Error as _;
use serde::{Deserialize, Deserializer};

use crate::models::TextPattern;

pub(crate) struct PatternSchema(TextPattern);

impl PatternSchema {
    pub(crate) fn into_pattern(self) -> TextPattern {
        self.0
    }
}

impl<'de> Deserialize<'de> for PatternSchema {
    fn deserialize<De>(deserializer: De) -> Result<Self, De::Error>
    where
        De: Deserializer<'de>,
    {
        let text = Box::<str>::deserialize(deserializer)?;
        TextPattern::new(&text).map(Self).map_err(De::Error::custom)
    }
}
