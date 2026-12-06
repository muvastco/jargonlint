use crate::models::Str;

#[derive(Debug)]
pub struct NameRule {
    pub case: Str,
    pub prefix: Vec<Str>,
    pub suffix: Vec<Str>,
}
