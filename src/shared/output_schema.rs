use serde::Deserialize;

use crate::model::Output;
use crate::shared::format_schema::FormatSchema;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct OutputSchema {
    cut_quotes_longer_than: usize,
    exit_failed: u8,
    format: FormatSchema,
}

impl OutputSchema {
    pub(crate) const fn into_output(self) -> (Output, u8) {
        let output = Output {
            cut_quotes_longer_than: self.cut_quotes_longer_than,
            format: self.format.into_format(),
        };
        (output, self.exit_failed)
    }
}
