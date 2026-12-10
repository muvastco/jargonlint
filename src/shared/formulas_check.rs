use garde::Validate;

use crate::model::FormulaConfig;

#[derive(Debug, Validate)]
pub(crate) struct FormulasCheck {
    #[garde(range(min = 1))]
    min_words: usize,
    #[garde(range(min = 1))]
    polysyllable: usize,
    #[garde(range(min = 0.0_f64))]
    smog_sample: f64,
}

impl FormulasCheck {
    pub(crate) const fn new(formulas: &FormulaConfig) -> Self {
        Self {
            min_words: formulas.min_words,
            polysyllable: formulas.polysyllable,
            smog_sample: formulas.smog_sample.0,
        }
    }
}
