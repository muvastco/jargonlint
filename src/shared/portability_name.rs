use core::fmt::{self, Display, Formatter};

use crate::model::Portability;

#[derive(Clone, Copy, Debug)]
pub(crate) struct PortabilityName(pub Portability);

impl Display for PortabilityName {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self.0 {
            Portability::Chars => write!(f, "chars"),
            Portability::Clash => write!(f, "clash"),
            Portability::Length => write!(f, "length"),
            Portability::Nfc => write!(f, "nfc"),
            Portability::Reserved => write!(f, "reserved"),
            Portability::Scripts => write!(f, "scripts"),
        }
    }
}
