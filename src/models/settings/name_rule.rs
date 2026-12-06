use crate::models::Str;

#[derive(Debug)]
pub struct NameRule {
    pub case: Str,
    pub each: Vec<Str>,
    pub first: Vec<Str>,
    pub last: Vec<Str>,
    pub prefix: Vec<Str>,
    pub suffix: Vec<Str>,
}
