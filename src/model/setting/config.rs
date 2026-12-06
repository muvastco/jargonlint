use crate::model::{
    GradeConfig, Output, PathConfig, PickConfig, RuleSet, SkipConfig, SymbolConfig, Syntax,
    WordConfig,
};

#[derive(Debug)]
pub struct Config {
    pub grade: GradeConfig,
    pub name: PickConfig,
    pub output: Output,
    pub path: PathConfig,
    pub rules: RuleSet,
    pub skip: SkipConfig,
    pub symbols: SymbolConfig,
    pub syntax: Syntax,
    pub text: PickConfig,
    pub words: WordConfig,
}
