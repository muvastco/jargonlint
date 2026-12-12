use crate::shared::{Pattern, Str};

#[derive(Debug)]
pub struct FieldRule {
    pub languages: Vec<Str>,
    pub pattern: Pattern,
    pub type_first: bool,
}
