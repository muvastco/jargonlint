use core::fmt::{self, Formatter};

use serde::de::{Error, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer};

pub(crate) struct HoleSchema {
    each: bool,
    names: Vec<Box<str>>,
}

impl HoleSchema {
    pub(crate) fn into_names(self) -> (Vec<Box<str>>, bool) {
        (self.names, self.each)
    }
}

impl<'de> Deserialize<'de> for HoleSchema {
    fn deserialize<De>(deserializer: De) -> Result<Self, De::Error>
    where
        De: Deserializer<'de>,
    {
        deserializer.deserialize_any(Self {
            each: false,
            names: Vec::with_capacity(usize::MIN),
        })
    }
}

impl<'de> Visitor<'de> for HoleSchema {
    type Value = Self;

    fn expecting(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(formatter, "a name or a list of names")
    }

    fn visit_seq<Seq>(mut self, mut seq: Seq) -> Result<Self, Seq::Error>
    where
        Seq: SeqAccess<'de>,
    {
        while let Some(name) = seq.next_element()? {
            self.names.push(name);
        }
        self.each = true;
        Ok(self)
    }

    fn visit_str<E>(mut self, v: &str) -> Result<Self, E>
    where
        E: Error,
    {
        self.names.push(Box::from(v));
        Ok(self)
    }
}
