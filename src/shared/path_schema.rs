use std::collections::HashMap;

use serde::Deserialize;

use crate::model::{NameSet, PathConfig};
use crate::shared::Str;
use crate::shared::anchored_schema::AnchoredSchema;
use crate::shared::name_rule_schema::NameRuleSchema;
use crate::shared::name_scope_schema::NameScopeSchema;
use crate::shared::portability_schema::PortabilitySchema;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PathSchema {
    check: Vec<Box<str>>,
    ends: HashMap<Box<str>, NameRuleSchema>,
    files: Option<NameRuleSchema>,
    folders: Option<NameRuleSchema>,
    forbid: Vec<Box<str>>,
    r#in: HashMap<Box<str>, NameScopeSchema>,
    portable: Vec<PortabilitySchema>,
    presets: Vec<Box<str>>,
    sigils: Vec<AnchoredSchema>,
    skip: Vec<Box<str>>,
    word_kinds: Vec<Box<str>>,
}

impl PathSchema {
    pub(crate) fn into_path(self) -> PathConfig {
        PathConfig {
            check: self.check.into_iter().map(Str::from).collect(),
            portable: self
                .portable
                .into_iter()
                .map(PortabilitySchema::into_portability)
                .collect(),
            presets: self.presets.into_iter().map(Str::from).collect(),
            set: NameSet {
                paths: NameScopeSchema::paths(self.r#in),
                scope: NameScopeSchema::scope(
                    self.ends,
                    (self.files, self.folders),
                    Vec::with_capacity(usize::MIN),
                    self.forbid,
                    self.sigils,
                ),
            },
            skip: self.skip.into_iter().map(Str::from).collect(),
            word_kinds: self
                .word_kinds
                .iter()
                .map(|kind| Str::lowercase(kind))
                .collect(),
        }
    }
}
