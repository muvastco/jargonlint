use serde::Deserialize;

use crate::infra::format_schema::FormatSchema;
use crate::models::Output;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct OutputSchema {
    cut_quotes_longer_than: usize,
    format: FormatSchema,
}

impl OutputSchema {
    pub(crate) const fn into_output(self) -> Output {
        Output {
            cut_quotes_longer_than: self.cut_quotes_longer_than,
            format: self.format.into_format(),
        }
    }
}
