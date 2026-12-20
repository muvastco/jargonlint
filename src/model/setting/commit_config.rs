use crate::shared::{Pattern, Str};

#[derive(Debug)]
pub struct CommitConfig {
    pub check: Vec<Str>,
    pub description: Pattern,
    pub file: Str,
    pub log: Vec<Str>,
    pub max_subject_chars: usize,
    pub require_scope: bool,
    pub scope: Pattern,
    pub scopes: Vec<Str>,
    pub skip: Pattern,
    pub strip: Vec<Pattern>,
    pub subject: Pattern,
    pub suffix: Pattern,
    pub types: Vec<Str>,
}
