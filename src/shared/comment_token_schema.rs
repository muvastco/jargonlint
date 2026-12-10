use serde::Deserialize;

use crate::model::CommentToken;
use crate::shared::comment_form_schema::CommentFormSchema;
use crate::shared::comment_kind_schema::CommentKindSchema;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CommentTokenSchema {
    form: CommentFormSchema,
    join: bool,
    kind: CommentKindSchema,
}

impl CommentTokenSchema {
    pub(crate) const fn into_comment_token(self) -> CommentToken {
        CommentToken {
            kind: self.kind.into_comment_kind(),
            form: self.form.into_comment_form(),
            join: self.join,
        }
    }
}
