use std::collections::HashMap;

use serde::Deserialize;

use crate::infra::anchored_schema::AnchoredSchema;
use crate::infra::name_rule_schema::NameRuleSchema;
use crate::infra::name_scope_schema::NameScopeSchema;
use crate::infra::portability_schema::PortabilitySchema;
use crate::model::{NameConfig, NameSet, Str};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct NamesSchema {
    ends: HashMap<Box<str>, NameRuleSchema>,
    exclude: Vec<Box<str>>,
    files: Option<NameRuleSchema>,
    fixed: Vec<Box<str>>,
    folders: Option<NameRuleSchema>,
    forbid: Vec<Box<str>>,
    include: Vec<Box<str>>,
    paths: HashMap<Box<str>, NameScopeSchema>,
    portable: Vec<PortabilitySchema>,
    presets: Vec<Box<str>>,
    sigils: Vec<AnchoredSchema>,
    word_kinds: Vec<Box<str>>,
}

impl NamesSchema {
    pub(crate) fn into_names(self) -> NameConfig {
        NameConfig {
            exclude: self.exclude.into_iter().map(Str::from).collect(),
            include: self.include.into_iter().map(Str::from).collect(),
            portable: self
                .portable
                .into_iter()
                .map(PortabilitySchema::into_portability)
                .collect(),
            presets: self.presets.into_iter().map(Str::from).collect(),
            set: NameSet {
                paths: NameScopeSchema::paths(self.paths),
                scope: NameScopeSchema::scope(
                    self.ends,
                    (self.files, self.folders),
                    self.fixed,
                    self.forbid,
                    self.sigils,
                ),
            },
            word_kinds: self
                .word_kinds
                .iter()
                .map(|kind| Str::lowercase(kind))
                .collect(),
        }
    }
}
