use serde::{Deserialize, Deserializer};

use crate::model::{COMMENT_PLACES, CommentPlace};
use crate::shared::CommentPlaceName;
use crate::shared::choice_schema::ChoiceSchema;

pub(crate) struct CommentPlaceSchema(CommentPlace);

impl CommentPlaceSchema {
    pub(crate) fn all() -> Vec<CommentPlace> {
        COMMENT_PLACES.to_vec()
    }

    pub(crate) const fn into_comment_place(self) -> CommentPlace {
        self.0
    }
}

impl<'de> Deserialize<'de> for CommentPlaceSchema {
    fn deserialize<De>(deserializer: De) -> Result<Self, De::Error>
    where
        De: Deserializer<'de>,
    {
        deserializer
            .deserialize_str(ChoiceSchema(COMMENT_PLACES, CommentPlaceName))
            .map(Self)
    }
}
