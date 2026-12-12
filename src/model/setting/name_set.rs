use crate::model::NameScope;
use crate::shared::Str;

#[derive(Debug)]
pub struct NameSet {
    pub paths: Vec<(Str, NameScope)>,
    pub scope: NameScope,
}
