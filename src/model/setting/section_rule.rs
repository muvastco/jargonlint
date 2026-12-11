use crate::model::{Pattern, Str};

#[derive(Debug)]
pub struct SectionRule {
    pub code: Pattern,
    pub heading: Pattern,
    pub languages: Vec<Str>,
}
