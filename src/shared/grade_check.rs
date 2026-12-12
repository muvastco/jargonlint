use garde::Validate;

use crate::model::GradeConfig;
use crate::shared::Num;

#[derive(Debug, Validate)]
pub(crate) struct GradeCheck {
    #[garde(range(min = 1, max = 5))]
    formulas_over: usize,
    #[garde(range(min = 1))]
    max_file_bytes: usize,
    #[garde(range(min = 1))]
    max_words: usize,
    #[garde(range(min = 1.0_f64))]
    rounding_scale: f64,
}

impl GradeCheck {
    pub(crate) const fn new(grade: &GradeConfig, rounding_scale: &Num) -> Self {
        Self {
            formulas_over: grade.formulas_over,
            max_file_bytes: grade.max_file_bytes,
            max_words: grade.max_words,
            rounding_scale: rounding_scale.0,
        }
    }
}
