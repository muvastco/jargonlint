use crate::model::{
    CommentRuleSet, FileRuleSet, FormulaConfig, NameRuleSet, Num, PruneRuleSet, SyllableRuleSet,
    SyntaxRuleSet, TextRuleSet,
};

#[derive(Debug)]
pub struct RuleSet {
    pub comments: CommentRuleSet,
    pub exit_failed: u8,
    pub files: FileRuleSet,
    pub formulas: FormulaConfig,
    pub path: NameRuleSet,
    pub prune: PruneRuleSet,
    pub rounding_scale: Num,
    pub syllables: SyllableRuleSet,
    pub syntax: SyntaxRuleSet,
    pub words: TextRuleSet,
}
