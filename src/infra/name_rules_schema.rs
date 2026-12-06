use std::collections::HashMap;

use serde::Deserialize;

use crate::infra::name_case_schema::NameCaseSchema;
use crate::infra::name_set_schema::NameSetSchema;
use crate::infra::name_style_schema::NameStyleSchema;
use crate::infra::pattern_schema::PatternSchema;
use crate::infra::portable_rules_schema::PortableRulesSchema;
use crate::models::{NameRules, Str};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct NameRulesSchema {
    cases: HashMap<Box<str>, NameCaseSchema>,
    dot: Box<str>,
    either: Box<str>,
    portable: PortableRulesSchema,
    presets: HashMap<Box<str>, NameSetSchema>,
    probe: Vec<Box<str>>,
    slash: Box<str>,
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
            dot: Str::from(self.dot),
            either: Str::from(self.either),
            portable: self.portable.into_portable_rules(),
            presets: self
                .presets
                .into_iter()
                .map(|(name, set)| (Str::from(name), set.into_name_set()))
                .collect(),
            probe: self.probe.iter().map(|word| Str::lowercase(word)).collect(),
            slash: Str::from(self.slash),
            styles: self
                .styles
                .into_iter()
                .map(|(name, style)| (Str::from(name), style.into_name_style()))
                .collect(),
            word: self.word.into_pattern(),
        }
    }
}
