use serde::Deserialize;

use crate::model::SymbolConfig;
use crate::shared::Str;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SymbolsSchema {
    allowed: Vec<char>,
    check: Vec<Box<str>>,
}

impl SymbolsSchema {
    pub(crate) fn into_symbols(self) -> SymbolConfig {
        SymbolConfig {
            allowed: self.allowed,
            check: self.check.into_iter().map(Str::from).collect(),
        }
    }
}
