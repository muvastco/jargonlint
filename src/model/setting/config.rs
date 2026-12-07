use core::num::NonZeroUsize;

use crate::model::{
    CommentConfig, GradeConfig, Output, PathConfig, PickConfig, RuleSet, SkipConfig, SymbolConfig,
    Syntax, WordConfig,
};

#[derive(Debug)]
pub struct Config {
    pub comments: CommentConfig,
    pub grade: GradeConfig,
    pub name: PickConfig,
    pub output: Output,
    pub path: PathConfig,
    pub rules: RuleSet,
    pub skip: SkipConfig,
    pub symbols: SymbolConfig,
    pub syntax: Syntax,
    pub text: PickConfig,
    pub threads: NonZeroUsize,
    pub words: WordConfig,
}
