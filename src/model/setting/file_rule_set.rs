use crate::model::Str;

#[derive(Debug)]
pub struct FileRuleSet {
    pub allowed: Str,
    pub byte_order_mark: char,
    pub config: Str,
    pub files: Str,
    pub include: Str,
    pub init_files: Vec<Str>,
    pub init_readability: Vec<Str>,
    pub init_symbols: Vec<Str>,
    pub negate: char,
    pub paths: Vec<Str>,
    pub readability: Str,
    pub root: Str,
    pub skip: Str,
    pub stdin: Str,
    pub stdout: Str,
    pub symbols: Str,
    pub words: Str,
}
