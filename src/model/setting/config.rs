use crate::model::{
    CommentConfig, FileConfig, FormulaConfig, GitConfig, GradeConfig, Output, PathConfig,
    PickConfig, PruneConfig, SkipConfig, SyllableConfig, SymbolConfig, Syntax, TermConfig,
    WordConfig,
};
use crate::shared::NonZeroUsize;

#[derive(Debug)]
pub struct Config {
    pub comments: CommentConfig,
    pub files: FileConfig,
    pub formulas: FormulaConfig,
    pub git: GitConfig,
    pub grade: GradeConfig,
    pub name: PickConfig,
    pub output: Output,
    pub path: PathConfig,
    pub prune: PruneConfig,
    pub skip: SkipConfig,
    pub symbols: SymbolConfig,
    pub syllables: SyllableConfig,
    pub syntax: Syntax,
    pub terms: TermConfig,
    pub text: PickConfig,
    pub threads: NonZeroUsize,
    pub words: WordConfig,
}
