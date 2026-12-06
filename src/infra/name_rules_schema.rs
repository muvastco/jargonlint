use std::collections::HashMap;

use serde::Deserialize;

use crate::infra::name_case_schema::NameCaseSchema;
use crate::infra::name_set_schema::NameSetSchema;
use crate::infra::name_style_schema::NameStyleSchema;
use crate::infra::pattern_schema::PatternSchema;
use crate::models::{NameRules, Str};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct NameRulesSchema {
    cases: HashMap<Box<str>, NameCaseSchema>,
    presets: HashMap<Box<str>, NameSetSchema>,
    probe: Vec<Box<str>>,
    styles: HashMap<Box<str>, NameStyleSchema>,
    word: PatternSchema,
}

impl NameRulesSchema {
    pub(crate) fn into_name_rules(self) -> NameRules {
        NameRules {
            cases: self
                .cases
                .into_iter()
                .map(|(name, case)| (Str::from(name), case.into_name_case()))
                .collect(),
            presets: self
                .presets
                .into_iter()
                .map(|(name, set)| (Str::from(name), set.into_name_set()))
                .collect(),
            probe: self.probe.iter().map(|word| Str::lowercase(word)).collect(),
            styles: self
                .styles
                .into_iter()
                .map(|(name, style)| (Str::from(name), style.into_name_style()))
                .collect(),
            word: self.word.into_pattern(),
        }
    }
}
