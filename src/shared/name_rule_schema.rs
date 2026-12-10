use serde::Deserialize;

use crate::model::{NameRule, Str};
use crate::shared::name_rule_table_schema::NameRuleTableSchema;

#[derive(Deserialize)]
#[serde(untagged)]
pub(crate) enum NameRuleSchema {
    Case(Box<str>),
    List(Vec<Self>),
    Table(NameRuleTableSchema),
}

impl NameRuleSchema {
    pub(crate) fn into_name_rules(self) -> Vec<NameRule> {
        let mut rules = Vec::with_capacity(usize::MIN);
        self.push_to(&mut rules);
        rules
    }

    fn push_to(self, rules: &mut Vec<NameRule>) {
        match self {
            Self::Case(case) => rules.push(NameRule {
                case: Str::from(case),
                each: Vec::with_capacity(usize::MIN),
                first: Vec::with_capacity(usize::MIN),
                last: Vec::with_capacity(usize::MIN),
                prefix: Vec::with_capacity(usize::MIN),
                suffix: Vec::with_capacity(usize::MIN),
            }),
            Self::List(list) => list.into_iter().for_each(|rule| rule.push_to(rules)),
            Self::Table(table) => rules.push(table.into_name_rule()),
        }
    }
}
