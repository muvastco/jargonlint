use crate::model::Str;

#[derive(Debug)]
pub struct DerivedTag {
    pub base: Str,
    pub ends: Vec<(Str, Str)>,
    pub is: Option<Str>,
}
