use crate::shared::{Pattern, Str};

#[derive(Debug)]
pub struct PortableRuleSet {
    pub chars: Pattern,
    pub max_name_bytes: usize,
    pub max_path_bytes: usize,
    pub reserved: Vec<Str>,
    pub scripts: Vec<Pattern>,
}
