use core::fmt::Write as _;

use serde::de::Error as _;
use serde::{Deserialize, Deserializer};

use crate::shared::{Pattern, StrBuf};

pub(crate) struct AnchoredSchema(Pattern);

impl AnchoredSchema {
    pub(crate) const fn into_pattern(self) -> Pattern {
        self.0
    }
}

impl<'de> Deserialize<'de> for AnchoredSchema {
    fn deserialize<De>(deserializer: De) -> Result<Self, De::Error>
    where
        De: Deserializer<'de>,
    {
        let text = Box::<str>::deserialize(deserializer)?;
        let mut anchored = StrBuf::new();
        write!(anchored, "^(?:{text})$").map_err(De::Error::custom)?;
        Pattern::new(anchored.as_str())
            .map(Self)
            .map_err(De::Error::custom)
    }
}
