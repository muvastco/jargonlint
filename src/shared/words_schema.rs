use serde::Deserialize;

use crate::model::WordConfig;
use crate::shared::Str;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct WordsSchema {
    common: Vec<Box<str>>,
    skip_longer_than: usize,
    skip_shorter_than: usize,
    terms: Vec<Box<str>>,
}

impl WordsSchema {
    pub(crate) fn into_words(self) -> WordConfig {
        WordConfig {
            common: self.common.into_iter().map(Str::from).collect(),
            skip_longer_than: self.skip_longer_than,
            skip_shorter_than: self.skip_shorter_than,
            terms: self.terms.into_iter().map(Str::from).collect(),
        }
    }
}
