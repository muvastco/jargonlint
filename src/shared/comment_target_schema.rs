use serde::Deserialize;

use crate::model::CommentTarget;
use crate::shared::comment_form_schema::CommentFormSchema;
use crate::shared::comment_kind_schema::CommentKindSchema;
use crate::shared::comment_place_schema::CommentPlaceSchema;
use crate::shared::pattern_schema::PatternSchema;
use crate::shared::{Pattern, Str};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CommentTargetSchema {
    check: Vec<Box<str>>,
    #[serde(default)]
    form: Option<Vec<CommentFormSchema>>,
    #[serde(default)]
    keep: Vec<PatternSchema>,
    #[serde(default)]
    kind: Option<Vec<CommentKindSchema>>,
    #[serde(default)]
    place: Option<Vec<CommentPlaceSchema>>,
    #[serde(default)]
    skip: Vec<Box<str>>,
}

impl CommentTargetSchema {
    pub(crate) fn into_comment_target(self) -> CommentTarget {
        CommentTarget {
            check: self.check.into_iter().map(Str::from).collect(),
            keep: self.keep.into_iter().map(Pattern::from).collect(),
            place: self.place.map_or_else(CommentPlaceSchema::all, |list| {
                list.into_iter()
                    .map(CommentPlaceSchema::into_comment_place)
                    .collect()
            }),
            kind: self.kind.map_or_else(CommentKindSchema::all, |list| {
                list.into_iter()
                    .map(CommentKindSchema::into_comment_kind)
                    .collect()
            }),
            form: self.form.map_or_else(CommentFormSchema::all, |list| {
                list.into_iter()
                    .map(CommentFormSchema::into_comment_form)
                    .collect()
            }),
            skip: self.skip.into_iter().map(Str::from).collect(),
        }
    }
}
