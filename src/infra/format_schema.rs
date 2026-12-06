use serde::Deserialize;

use crate::models::Format;

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum FormatSchema {
    Compact,
    Stylish,
    Words,
    Unix,
}

impl FormatSchema {
    pub(crate) const fn into_format(self) -> Format {
        match self {
            Self::Compact => Format::Compact,
            Self::Stylish => Format::Stylish,
            Self::Words => Format::Words,
            Self::Unix => Format::Unix,
        }
    }
}
