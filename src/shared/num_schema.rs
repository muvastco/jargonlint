use core::fmt::Write as _;

use serde::de::Error as _;
use serde::{Deserialize, Deserializer};

use crate::model::{Num, StrBuf};
use crate::shared::RunFault;

pub(crate) struct NumSchema(Num);

impl NumSchema {
    pub(crate) const fn into_num(self) -> Num {
        self.0
    }
}

impl<'de> Deserialize<'de> for NumSchema {
    fn deserialize<De>(deserializer: De) -> Result<Self, De::Error>
    where
        De: Deserializer<'de>,
    {
        let value = f64::deserialize(deserializer)?;
        let mut text = StrBuf::new();
        write!(text, "{value}").map_err(De::Error::custom)?;
        Num::finite(Some(value), || text.take())
            .map(Self)
            .map_err(|error| De::Error::custom(RunFault(error)))
    }
}
