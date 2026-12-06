use serde::Deserialize;

use crate::infra::comment_form_schema::CommentFormSchema;
use crate::infra::comment_kind_schema::CommentKindSchema;
use crate::infra::comment_place_schema::CommentPlaceSchema;
use crate::infra::pattern_schema::PatternSchema;
use crate::models::{CommentTarget, Str};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CommentTargetSchema {
    #[serde(default)]
    exclude: Vec<Box<str>>,
    include: Vec<Box<str>>,
    #[serde(default)]
    keep: Vec<PatternSchema>,
    #[serde(default)]
    place: Option<Vec<CommentPlaceSchema>>,
    #[serde(default)]
    kind: Option<Vec<CommentKindSchema>>,
    #[serde(default)]
    form: Option<Vec<CommentFormSchema>>,
}

impl CommentTargetSchema {
    pub(crate) fn into_comment_target(self) -> CommentTarget {
        CommentTarget {
            exclude: self.exclude.into_iter().map(Str::from).collect(),
            include: self.include.into_iter().map(Str::from).collect(),
            keep: self
                .keep
                .into_iter()
                .map(PatternSchema::into_pattern)
                .collect(),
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
        }
    }
}
