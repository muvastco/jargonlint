use serde::Deserialize;

use crate::models::CommentKind;

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum CommentKindSchema {
    Doc,
    Plain,
}

impl CommentKindSchema {
    pub(crate) fn all() -> Vec<CommentKind> {
        [Self::Doc, Self::Plain]
            .into_iter()
            .map(Self::into_comment_kind)
            .collect()
    }

    pub(crate) const fn into_comment_kind(self) -> CommentKind {
        match self {
            Self::Doc => CommentKind::Doc,
            Self::Plain => CommentKind::Plain,
        }
    }
}
