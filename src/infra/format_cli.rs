use clap::ValueEnum;

use crate::models::Format;

#[derive(Debug, Clone, Copy, ValueEnum)]
pub(crate) enum FormatCli {
    Compact,
    Stylish,
    Words,
    Unix,
}

impl FormatCli {
    pub(crate) const fn into_format(self) -> Format {
        match self {
            Self::Compact => Format::Compact,
            Self::Stylish => Format::Stylish,
            Self::Words => Format::Words,
            Self::Unix => Format::Unix,
        }
    }
}
