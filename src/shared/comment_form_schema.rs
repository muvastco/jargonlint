use serde::{Deserialize, Deserializer};

use crate::model::{COMMENT_FORMS, CommentForm};
use crate::shared::CommentFormName;
use crate::shared::choice_schema::ChoiceSchema;

pub(crate) struct CommentFormSchema(CommentForm);

impl CommentFormSchema {
    pub(crate) fn all() -> Vec<CommentForm> {
        COMMENT_FORMS.to_vec()
    }

    pub(crate) const fn into_comment_form(self) -> CommentForm {
        self.0
    }
}

impl<'de> Deserialize<'de> for CommentFormSchema {
    fn deserialize<De>(deserializer: De) -> Result<Self, De::Error>
    where
        De: Deserializer<'de>,
    {
        deserializer
            .deserialize_str(ChoiceSchema(COMMENT_FORMS, CommentFormName))
            .map(Self)
    }
}
