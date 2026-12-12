use std::collections::HashMap;

use serde::Deserialize;

use crate::model::{NameRule, NameScope};
use crate::shared::Str;
use crate::shared::anchored_schema::AnchoredSchema;
use crate::shared::name_rule_schema::NameRuleSchema;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct NameScopeSchema {
    #[serde(default)]
    ends: HashMap<Box<str>, NameRuleSchema>,
    files: Option<NameRuleSchema>,
    folders: Option<NameRuleSchema>,
    #[serde(default)]
    forbid: Vec<Box<str>>,
    #[serde(default)]
    sigils: Vec<AnchoredSchema>,
    #[serde(default)]
    skip: Vec<Box<str>>,
}

impl NameScopeSchema {
    pub(crate) fn into_name_scope(self) -> NameScope {
        Self::scope(
            self.ends,
            (self.files, self.folders),
            self.skip,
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
        rule.map_or_else(
            || Vec::with_capacity(usize::MIN),
            NameRuleSchema::into_name_rules,
        )
    }

    pub(crate) fn scope(
        ends: HashMap<Box<str>, NameRuleSchema>,
        (files, folders): (Option<NameRuleSchema>, Option<NameRuleSchema>),
        skip: Vec<Box<str>>,
        forbid: Vec<Box<str>>,
        sigils: Vec<AnchoredSchema>,
    ) -> NameScope {
        NameScope {
            ends: ends
                .into_iter()
                .map(|(end, rule)| (Str::from(end), rule.into_name_rules()))
                .collect(),
            files: Self::rules(files),
            folders: Self::rules(folders),
            forbid: forbid.into_iter().map(Str::from).collect(),
            sigils: sigils
                .into_iter()
                .map(AnchoredSchema::into_pattern)
                .collect(),
            skip: skip.into_iter().map(Str::from).collect(),
        }
    }
}
