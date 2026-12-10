use std::collections::HashMap;

use serde::Deserialize;

use crate::model::NameSet;
use crate::shared::anchored_schema::AnchoredSchema;
use crate::shared::name_rule_schema::NameRuleSchema;
use crate::shared::name_scope_schema::NameScopeSchema;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct NameSetSchema {
    #[serde(default)]
    ends: HashMap<Box<str>, NameRuleSchema>,
    files: Option<NameRuleSchema>,
    folders: Option<NameRuleSchema>,
    #[serde(default)]
    forbid: Vec<Box<str>>,
    #[serde(default)]
    r#in: HashMap<Box<str>, NameScopeSchema>,
    #[serde(default)]
    sigils: Vec<AnchoredSchema>,
    #[serde(default)]
    skip: Vec<Box<str>>,
}

impl NameSetSchema {
    pub(crate) fn into_name_set(self) -> NameSet {
        NameSet {
            paths: NameScopeSchema::paths(self.r#in),
            scope: NameScopeSchema::scope(
                self.ends,
                (self.files, self.folders),
                self.skip,
                self.forbid,
                self.sigils,
            ),
        }
    }
}
