use crate::models::{NameScope, Str};

#[derive(Debug)]
pub struct NameSet {
    pub paths: Vec<(Str, NameScope)>,
    pub scope: NameScope,
}
