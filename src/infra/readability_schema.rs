use serde::Deserialize;

use crate::infra::num_schema::NumSchema;
use crate::models::{Readability, Str};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ReadabilitySchema {
    formulas_over_grade: usize,
    include: Vec<Box<str>>,
    max_file_bytes: usize,
    max_grade: NumSchema,
    max_negative_words: usize,
    max_words: usize,
    skip_sentences_shorter_than: usize,
}

impl ReadabilitySchema {
    pub(crate) fn into_readability(self) -> Readability {
        Readability {
            formulas_over_grade: self.formulas_over_grade,
            include: self.include.into_iter().map(Str::from).collect(),
            max_file_bytes: self.max_file_bytes,
            max_grade: self.max_grade.into_num(),
            max_negative_words: self.max_negative_words,
            max_words: self.max_words,
            skip_sentences_shorter_than: self.skip_sentences_shorter_than,
        }
    }
}
