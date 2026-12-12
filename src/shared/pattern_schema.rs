use serde::de::Error as _;
use serde::{Deserialize, Deserializer};

use crate::shared::Pattern;

pub(crate) struct PatternSchema(pub Pattern);

impl<'de> Deserialize<'de> for PatternSchema {
    fn deserialize<De>(deserializer: De) -> Result<Self, De::Error>
    where
        De: Deserializer<'de>,
    {
        let text = Box::<str>::deserialize(deserializer)?;
        Pattern::new(&text).map(Self).map_err(De::Error::custom)
    }
}
