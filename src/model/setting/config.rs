use crate::model::{
    FileConfig, NameConfig, Output, Readability, RuleSet, SymbolConfig, Syntax, WordConfig,
};

#[derive(Debug)]
pub struct Config {
    pub files: FileConfig,
    pub names: NameConfig,
    pub output: Output,
    pub readability: Readability,
    pub rules: RuleSet,
    pub symbols: SymbolConfig,
    pub syntax: Syntax,
    pub words: WordConfig,
}
