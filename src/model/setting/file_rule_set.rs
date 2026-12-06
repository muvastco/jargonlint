use crate::model::Str;

#[derive(Debug)]
pub struct FileRuleSet {
    pub allowed: Str,
    pub byte_order_mark: char,
    pub check: Str,
    pub config: Str,
    pub git: Str,
    pub grade: Str,
    pub init_grade: Vec<Str>,
    pub init_skip: Vec<Str>,
    pub init_symbols: Vec<Str>,
    pub init_text: Vec<Str>,
    pub negate: char,
    pub paths: Vec<Str>,
    pub root: Str,
    pub skip: Str,
    pub stdin: Str,
    pub stdout: Str,
    pub symbols: Str,
    pub text: Str,
    pub words: Str,
}
