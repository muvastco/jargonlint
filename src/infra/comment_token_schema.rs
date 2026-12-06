use serde::Deserialize;

use crate::infra::comment_form_schema::CommentFormSchema;
use crate::infra::comment_kind_schema::CommentKindSchema;
use crate::models::CommentToken;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CommentTokenSchema {
    kind: CommentKindSchema,
    form: CommentFormSchema,
}

impl CommentTokenSchema {
    pub(crate) const fn into_comment_token(self) -> CommentToken {
        CommentToken {
            kind: self.kind.into_comment_kind(),
            form: self.form.into_comment_form(),
        }
    }
}
