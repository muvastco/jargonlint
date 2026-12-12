use serde::Deserialize;

use crate::model::FieldRule;
use crate::shared::Str;
use crate::shared::pattern_schema::PatternSchema;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct FieldRulesSchema {
    languages: Vec<Box<str>>,
    pattern: PatternSchema,
    #[serde(default)]
    type_first: bool,
}

impl FieldRulesSchema {
    pub(crate) fn into_field_rule(self) -> FieldRule {
        FieldRule {
            languages: self.languages.into_iter().map(Str::from).collect(),
            pattern: self.pattern.0,
            type_first: self.type_first,
        }
    }
}
