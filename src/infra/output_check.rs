use garde::Validate;

use crate::models::Output;

#[derive(Debug, Validate)]
pub(crate) struct OutputCheck {
    #[garde(range(min = 1))]
    cut_quotes_longer_than: usize,
}

impl OutputCheck {
    pub(crate) const fn new(output: &Output) -> Self {
        Self {
            cut_quotes_longer_than: output.cut_quotes_longer_than,
        }
    }
}
