use std::collections::HashMap;

use serde::Deserialize;

use crate::infra::anchored_schema::AnchoredSchema;
use crate::infra::name_rule_schema::NameRuleSchema;
use crate::models::{NameRule, NameScope, Str};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct NameScopeSchema {
    #[serde(default)]
    ends: HashMap<Box<str>, NameRuleSchema>,
    files: Option<NameRuleSchema>,
    #[serde(default)]
    fixed: Vec<Box<str>>,
    folders: Option<NameRuleSchema>,
    #[serde(default)]
    forbid: Vec<Box<str>>,
    #[serde(default)]
    sigils: Vec<AnchoredSchema>,
}

impl NameScopeSchema {
    pub(crate) fn into_name_scope(self) -> NameScope {
        Self::scope(
            self.ends,
            (self.files, self.folders),
            self.fixed,
            self.forbid,
            self.sigils,
        )
    }

    pub(crate) fn paths(paths: HashMap<Box<str>, Self>) -> Vec<(Str, NameScope)> {
        let mut paths: Vec<(Str, NameScope)> = paths
            .into_iter()
            .map(|(path, scope)| (Str::from(path), scope.into_name_scope()))
            .collect();
        paths.sort_by(|left, right| left.0.cmp(&right.0));
        paths
    }

    fn rules(rule: Option<NameRuleSchema>) -> Vec<NameRule> {
        rule.map_or_else(Vec::new, NameRuleSchema::into_name_rules)
    }

    pub(crate) fn scope(
        ends: HashMap<Box<str>, NameRuleSchema>,
        (files, folders): (Option<NameRuleSchema>, Option<NameRuleSchema>),
        fixed: Vec<Box<str>>,
        forbid: Vec<Box<str>>,
        sigils: Vec<AnchoredSchema>,
    ) -> NameScope {
        NameScope {
            ends: ends
                .into_iter()
                .map(|(end, rule)| (Str::from(end), rule.into_name_rules()))
                .collect(),
            files: Self::rules(files),
            fixed: fixed.into_iter().map(Str::from).collect(),
            folders: Self::rules(folders),
            forbid: forbid.into_iter().map(Str::from).collect(),
            sigils: sigils
                .into_iter()
                .map(AnchoredSchema::into_pattern)
                .collect(),
        }
    }
}
