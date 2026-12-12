use serde::Deserialize;

use crate::model::GradeConfig;
use crate::shared::num_schema::NumSchema;
use crate::shared::{Num, Str};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct GradeSchema {
    check: Vec<Box<str>>,
    formulas_over: usize,
    max: NumSchema,
    max_file_bytes: usize,
    max_negative_words: usize,
    max_words: usize,
    rounding_scale: NumSchema,
    skip_sentences_shorter_than: usize,
}

impl GradeSchema {
    pub(crate) fn into_grade(self) -> (GradeConfig, Num) {
        let grade = GradeConfig {
            check: self.check.into_iter().map(Str::from).collect(),
            formulas_over: self.formulas_over,
            max: self.max.into_num(),
            max_file_bytes: self.max_file_bytes,
            max_negative_words: self.max_negative_words,
            max_words: self.max_words,
            skip_sentences_shorter_than: self.skip_sentences_shorter_than,
        };
        (grade, self.rounding_scale.into_num())
    }
}
