use serde::Deserialize;

use crate::model::PortableRuleSet;
use crate::shared::anchored_schema::AnchoredSchema;
use crate::shared::pattern_schema::PatternSchema;
use crate::shared::{Pattern, Str};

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
            chars: Pattern::from(self.chars),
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
