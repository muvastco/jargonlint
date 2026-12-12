use serde::Deserialize;

use crate::model::NameCase;
use crate::shared::Str;
use crate::shared::anchored_schema::AnchoredSchema;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct NameCaseSchema {
    #[serde(default)]
    first: Vec<Box<str>>,
    max_words: Option<usize>,
    #[serde(default)]
    numbers: Vec<Box<str>>,
    pattern: Option<AnchoredSchema>,
    #[serde(default)]
    rest: Vec<Box<str>>,
    #[serde(default)]
    separator: Box<str>,
}

impl NameCaseSchema {
    pub(crate) fn into_name_case(self) -> NameCase {
        NameCase {
            first: self.first.into_iter().map(Str::from).collect(),
            max_words: self.max_words,
            numbers: self.numbers.into_iter().map(Str::from).collect(),
            pattern: self.pattern.map(AnchoredSchema::into_pattern),
            rest: self.rest.into_iter().map(Str::from).collect(),
            separator: Str::from(self.separator),
        }
    }
}
