use serde::Deserialize;

use crate::model::NameRule;
use crate::shared::Str;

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
            each: Self::kinds(&self.each),
            first: Self::kinds(&self.first),
            last: Self::kinds(&self.last),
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

    fn kinds(kinds: &[Box<str>]) -> Vec<Str> {
        kinds.iter().map(|kind| Str::lowercase(kind)).collect()
    }
}
