use serde::Deserialize;

use crate::infra::anchored_schema::AnchoredSchema;
use crate::infra::pattern_schema::PatternSchema;
use crate::model::{PortableRuleSet, Str};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PortableRulesSchema {
    chars: PatternSchema,
    max_name_bytes: usize,
    max_path_bytes: usize,
    reserved: Vec<Box<str>>,
    scripts: Vec<AnchoredSchema>,
}

impl PortableRulesSchema {
    pub(crate) fn into_portable_rules(self) -> PortableRuleSet {
        PortableRuleSet {
            chars: self.chars.into_pattern(),
            max_name_bytes: self.max_name_bytes,
            max_path_bytes: self.max_path_bytes,
            reserved: self
                .reserved
                .iter()
                .map(|stem| Str::lowercase(stem))
                .collect(),
            scripts: self
                .scripts
                .into_iter()
                .map(AnchoredSchema::into_pattern)
                .collect(),
        }
    }
}
