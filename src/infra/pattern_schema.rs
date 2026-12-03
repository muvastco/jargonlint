use serde::de::Error as _;
use serde::{Deserialize, Deserializer};

use crate::models::Pattern;

pub(crate) struct PatternSchema(Pattern);

impl PatternSchema {
    pub(crate) fn into_pattern(self) -> Pattern {
        self.0
    }
}

impl<'de> Deserialize<'de> for PatternSchema {
    fn deserialize<De>(deserializer: De) -> Result<Self, De::Error>
    where
        De: Deserializer<'de>,
    {
        let text = Box::<str>::deserialize(deserializer)?;
        Pattern::new(&text).map(Self).map_err(De::Error::custom)
    }
}
