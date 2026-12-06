use serde::Deserialize;

use crate::models::CommentForm;

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum CommentFormSchema {
    Block,
    Line,
}

impl CommentFormSchema {
    pub(crate) fn all() -> Vec<CommentForm> {
        [Self::Block, Self::Line]
            .into_iter()
            .map(Self::into_comment_form)
            .collect()
    }

    pub(crate) const fn into_comment_form(self) -> CommentForm {
        match self {
            Self::Block => CommentForm::Block,
            Self::Line => CommentForm::Line,
        }
    }
}
