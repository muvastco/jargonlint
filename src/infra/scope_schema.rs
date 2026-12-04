use serde::Deserialize;

use crate::models::Scope;

#[derive(Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum ScopeSchema {
    #[default]
    Anywhere,
    Inner,
}

impl ScopeSchema {
    pub(crate) const fn into_scope(self) -> Scope {
        match self {
            Self::Anywhere => Scope::Anywhere,
            Self::Inner => Scope::Inner,
        }
    }
}
