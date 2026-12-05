use std::collections::HashMap;
use std::sync::OnceLock;

use crate::models::Str;

#[derive(Debug)]
pub struct Memo<Value> {
    slots: OnceLock<HashMap<Str, OnceLock<Option<Value>>>>,
}

impl<Value> Memo<Value> {
    pub fn get<Keys, Build>(&self, keys: Keys, tries: &[&str], build: Build) -> Option<&Value>
    where
        Keys: FnOnce() -> Vec<Str>,
        Build: FnOnce(&str) -> Option<Value>,
    {
        let slots = self.slots.get_or_init(|| {
            keys()
                .into_iter()
                .map(|key| (key, OnceLock::new()))
                .collect()
        });
        let (key, slot) = tries.iter().find_map(|&key| slots.get_key_value(key))?;
        slot.get_or_init(|| build(key)).as_ref()
    }
}

impl<Value> Default for Memo<Value> {
    fn default() -> Self {
        Self {
            slots: OnceLock::new(),
        }
    }
}
