use serde::Deserialize;

use crate::infra::name_rule_table_schema::NameRuleTableSchema;
use crate::models::{NameRule, Str};

#[derive(Deserialize)]
#[serde(untagged)]
pub(crate) enum NameRuleSchema {
    Case(Box<str>),
    List(Vec<Self>),
    Table(NameRuleTableSchema),
}

impl NameRuleSchema {
    pub(crate) fn into_name_rules(self) -> Vec<NameRule> {
        let mut rules = Vec::new();
        self.push_to(&mut rules);
        rules
    }

    fn push_to(self, rules: &mut Vec<NameRule>) {
        match self {
            Self::Case(case) => rules.push(NameRule {
                case: Str::from(case),
                each: Vec::new(),
                first: Vec::new(),
                last: Vec::new(),
                prefix: Vec::new(),
                suffix: Vec::new(),
            }),
            Self::List(list) => list.into_iter().for_each(|rule| rule.push_to(rules)),
            Self::Table(table) => rules.push(table.into_name_rule()),
        }
    }
}
