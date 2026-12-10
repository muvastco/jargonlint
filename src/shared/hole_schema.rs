use serde::Deserialize;

#[derive(Deserialize)]
#[serde(untagged)]
pub(crate) enum HoleSchema {
    Each(Vec<Box<str>>),
    One(Box<str>),
}

impl HoleSchema {
    pub(crate) fn into_names(self) -> (Vec<Box<str>>, bool) {
        match self {
            Self::Each(names) => (names, true),
            Self::One(name) => (vec![name], false),
        }
    }
}
