use serde::Deserialize;

use crate::models::CommentPlace;

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum CommentPlaceSchema {
    OwnLine,
    Trailing,
}

impl CommentPlaceSchema {
    pub(crate) fn all() -> Vec<CommentPlace> {
        [Self::OwnLine, Self::Trailing]
            .into_iter()
            .map(Self::into_comment_place)
            .collect()
    }

    pub(crate) const fn into_comment_place(self) -> CommentPlace {
        match self {
            Self::OwnLine => CommentPlace::OwnLine,
            Self::Trailing => CommentPlace::Trailing,
        }
    }
}
