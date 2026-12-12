use serde::Deserialize;

use crate::model::SectionRule;
use crate::shared::Str;
use crate::shared::pattern_schema::PatternSchema;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SectionRulesSchema {
    code: PatternSchema,
    heading: PatternSchema,
    languages: Vec<Box<str>>,
}

impl SectionRulesSchema {
    pub(crate) fn into_section_rule(self) -> SectionRule {
        SectionRule {
            code: self.code.0,
            heading: self.heading.0,
            languages: self.languages.into_iter().map(Str::from).collect(),
        }
    }
}
