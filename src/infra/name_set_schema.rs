use std::collections::HashMap;

use serde::Deserialize;

use crate::infra::anchored_schema::AnchoredSchema;
use crate::infra::name_rule_schema::NameRuleSchema;
use crate::infra::name_scope_schema::NameScopeSchema;
use crate::models::NameSet;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct NameSetSchema {
    #[serde(default)]
    ends: HashMap<Box<str>, NameRuleSchema>,
    files: Option<NameRuleSchema>,
    #[serde(default)]
    fixed: Vec<Box<str>>,
    folders: Option<NameRuleSchema>,
    #[serde(default)]
    forbid: Vec<Box<str>>,
    #[serde(default)]
    paths: HashMap<Box<str>, NameScopeSchema>,
    #[serde(default)]
    sigils: Vec<AnchoredSchema>,
}

impl NameSetSchema {
    pub(crate) fn into_name_set(self) -> NameSet {
        NameSet {
            paths: NameScopeSchema::paths(self.paths),
            scope: NameScopeSchema::scope(
                self.ends,
                (self.files, self.folders),
                self.fixed,
                self.forbid,
                self.sigils,
            ),
        }
    }
}
