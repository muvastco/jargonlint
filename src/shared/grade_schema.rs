use serde::Deserialize;

use crate::model::GradeConfig;
use crate::shared::Str;
use crate::shared::num_schema::NumSchema;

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
    size_check: Vec<Box<str>>,
    skip_sentences_shorter_than: usize,
}

impl GradeSchema {
    pub(crate) fn into_grade(self) -> GradeConfig {
        GradeConfig {
            check: self.check.into_iter().map(Str::from).collect(),
            formulas_over: self.formulas_over,
            max: self.max.into_num(),
            max_file_bytes: self.max_file_bytes,
            max_negative_words: self.max_negative_words,
            max_words: self.max_words,
            rounding_scale: self.rounding_scale.into_num(),
            size_check: self.size_check.into_iter().map(Str::from).collect(),
            skip_sentences_shorter_than: self.skip_sentences_shorter_than,
        }
    }
}
