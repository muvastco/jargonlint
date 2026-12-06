use serde::Deserialize;

use crate::models::Symbols;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SymbolsSchema {
    allowed: Vec<char>,
}

impl SymbolsSchema {
    pub(crate) fn into_symbols(self) -> Symbols {
        Symbols {
            allowed: self.allowed,
        }
    }
}
