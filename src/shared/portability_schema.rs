use serde::{Deserialize, Deserializer};

use crate::model::{PORTABILITIES, Portability};
use crate::shared::PortabilityName;
use crate::shared::choice_schema::ChoiceSchema;

pub(crate) struct PortabilitySchema(Portability);

impl PortabilitySchema {
    pub(crate) const fn into_portability(self) -> Portability {
        self.0
    }
}

impl<'de> Deserialize<'de> for PortabilitySchema {
    fn deserialize<De>(deserializer: De) -> Result<Self, De::Error>
    where
        De: Deserializer<'de>,
    {
        deserializer
            .deserialize_str(ChoiceSchema(PORTABILITIES, PortabilityName))
            .map(Self)
    }
}
