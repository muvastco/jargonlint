use serde::Deserialize;

use crate::models::{NameRule, Str};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct NameRuleTableSchema {
    case: Box<str>,
    #[serde(default)]
    each: Vec<Box<str>>,
    #[serde(default)]
    first: Vec<Box<str>>,
    #[serde(default)]
    last: Vec<Box<str>>,
    #[serde(default)]
    prefix: Vec<Box<str>>,
    #[serde(default)]
    suffix: Vec<Box<str>>,
}

impl NameRuleTableSchema {
    pub(crate) fn into_name_rule(self) -> NameRule {
        NameRule {
            case: Str::from(self.case),
            each: Self::tags(&self.each),
            first: Self::tags(&self.first),
            last: Self::tags(&self.last),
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

    fn tags(tags: &[Box<str>]) -> Vec<Str> {
        tags.iter().map(|tag| Str::lowercase(tag)).collect()
    }
}
