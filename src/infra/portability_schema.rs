use serde::Deserialize;

use crate::models::Portability;

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum PortabilitySchema {
    Chars,
    Clash,
    Length,
    Nfc,
    Reserved,
    Scripts,
}

impl PortabilitySchema {
    pub(crate) const fn into_portability(self) -> Portability {
        match self {
            Self::Chars => Portability::Chars,
            Self::Clash => Portability::Clash,
            Self::Length => Portability::Length,
            Self::Nfc => Portability::Nfc,
            Self::Reserved => Portability::Reserved,
            Self::Scripts => Portability::Scripts,
        }
    }
}
