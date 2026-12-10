use serde::Deserialize;

use crate::model::{Str, WordConfig};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct WordsSchema {
    allowed: Vec<Box<str>>,
    skip_longer_than: usize,
    skip_shorter_than: usize,
}

impl WordsSchema {
    pub(crate) fn into_words(self) -> WordConfig {
        WordConfig {
            allowed: self.allowed.into_iter().map(Str::from).collect(),
            skip_longer_than: self.skip_longer_than,
            skip_shorter_than: self.skip_shorter_than,
        }
    }
}
