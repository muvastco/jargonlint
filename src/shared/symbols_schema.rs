use serde::Deserialize;

use crate::model::SymbolConfig;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SymbolsSchema {
    allowed: Vec<char>,
}

impl SymbolsSchema {
    pub(crate) fn into_symbols(self) -> SymbolConfig {
        SymbolConfig {
            allowed: self.allowed,
        }
    }
}
