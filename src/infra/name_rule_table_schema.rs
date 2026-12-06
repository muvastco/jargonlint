use serde::Deserialize;

use crate::models::{NameRule, Str};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct NameRuleTableSchema {
    case: Box<str>,
    #[serde(default)]
    prefix: Vec<Box<str>>,
    #[serde(default)]
    suffix: Vec<Box<str>>,
}

impl NameRuleTableSchema {
    pub(crate) fn into_name_rule(self) -> NameRule {
        NameRule {
            case: Str::from(self.case),
            prefix: self
                .prefix
                .iter()
                .map(|word| Str::lowercase(word))
                .collect(),
            suffix: self
                .suffix
                .iter()
                .map(|word| Str::lowercase(word))
                .collect(),
        }
    }
}
