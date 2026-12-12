use core::fmt::{self, Formatter};

use serde::de::value::MapAccessDeserializer;
use serde::de::{Error, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer};

use crate::model::NameRule;
use crate::shared::Str;
use crate::shared::name_rule_table_schema::NameRuleTableSchema;

pub(crate) struct NameRuleSchema(Vec<NameRule>);

impl NameRuleSchema {
    pub(crate) fn into_name_rules(self) -> Vec<NameRule> {
        self.0
    }
}

impl<'de> Deserialize<'de> for NameRuleSchema {
    fn deserialize<De>(deserializer: De) -> Result<Self, De::Error>
    where
        De: Deserializer<'de>,
    {
        deserializer.deserialize_any(Self(Vec::with_capacity(usize::MIN)))
    }
}

impl<'de> Visitor<'de> for NameRuleSchema {
    type Value = Self;

    fn expecting(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(formatter, "a case, a rule table or a list of them")
    }

    fn visit_map<Map>(mut self, map: Map) -> Result<Self, Map::Error>
    where
        Map: MapAccess<'de>,
    {
        let table = NameRuleTableSchema::deserialize(MapAccessDeserializer::new(map))?;
        self.0.push(table.into_name_rule());
        Ok(self)
    }

    fn visit_seq<Seq>(mut self, mut seq: Seq) -> Result<Self, Seq::Error>
    where
        Seq: SeqAccess<'de>,
    {
        while let Some(rule) = seq.next_element::<Self>()? {
            self.0.extend(rule.0);
        }
        Ok(self)
    }

    fn visit_str<E>(mut self, v: &str) -> Result<Self, E>
    where
        E: Error,
    {
        self.0.push(NameRule {
            case: Str::from(v),
            each: Vec::with_capacity(usize::MIN),
            first: Vec::with_capacity(usize::MIN),
            last: Vec::with_capacity(usize::MIN),
            prefix: Vec::with_capacity(usize::MIN),
            suffix: Vec::with_capacity(usize::MIN),
        });
        Ok(self)
    }
}
