use serde::{Deserialize, Deserializer};

use crate::model::{RENDERS, Render};
use crate::shared::RenderName;
use crate::shared::choice_schema::ChoiceSchema;

pub(crate) struct RenderSchema(Render);

impl RenderSchema {
    pub(crate) const fn into_render(self) -> Render {
        self.0
    }
}

impl<'de> Deserialize<'de> for RenderSchema {
    fn deserialize<De>(deserializer: De) -> Result<Self, De::Error>
    where
        De: Deserializer<'de>,
    {
        deserializer
            .deserialize_str(ChoiceSchema(RENDERS, RenderName))
            .map(Self)
    }
}
