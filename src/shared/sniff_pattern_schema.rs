use serde::de::Error as _;
use serde::{Deserialize, Deserializer};

use crate::shared::SniffPattern;

pub(crate) struct SniffPatternSchema(SniffPattern);

impl SniffPatternSchema {
    pub(crate) fn into_sniff_pattern(self) -> SniffPattern {
        self.0
    }
}

impl<'de> Deserialize<'de> for SniffPatternSchema {
    fn deserialize<De>(deserializer: De) -> Result<Self, De::Error>
    where
        De: Deserializer<'de>,
    {
        let text = Box::<str>::deserialize(deserializer)?;
        SniffPattern::new(&text)
            .map(Self)
            .map_err(De::Error::custom)
    }
}
