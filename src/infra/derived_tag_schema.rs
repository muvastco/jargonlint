use serde::Deserialize;

use crate::model::{DerivedTag, Str};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct DerivedTagSchema {
    base: Box<str>,
    ends: Vec<(Box<str>, Box<str>)>,
    is: Option<Box<str>>,
}

impl DerivedTagSchema {
    pub(crate) fn into_derived_tag(self) -> DerivedTag {
        DerivedTag {
            base: Str::from(self.base),
            ends: self
                .ends
                .iter()
                .map(|(strip, add)| (Str::lowercase(strip), Str::lowercase(add)))
                .collect(),
            is: self.is.as_deref().map(Str::lowercase),
        }
    }
}
