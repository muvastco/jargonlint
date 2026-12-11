use serde::{Deserialize, Deserializer};

use crate::model::{COMMENT_KINDS, CommentKind};
use crate::shared::CommentKindName;
use crate::shared::choice_schema::ChoiceSchema;

pub(crate) struct CommentKindSchema(CommentKind);

impl CommentKindSchema {
    pub(crate) fn all() -> Vec<CommentKind> {
        COMMENT_KINDS.to_vec()
    }

    pub(crate) const fn into_comment_kind(self) -> CommentKind {
        self.0
    }
}

impl<'de> Deserialize<'de> for CommentKindSchema {
    fn deserialize<De>(deserializer: De) -> Result<Self, De::Error>
    where
        De: Deserializer<'de>,
    {
        deserializer
            .deserialize_str(ChoiceSchema(COMMENT_KINDS, CommentKindName))
            .map(Self)
    }
}
