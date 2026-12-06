use crate::models::{
    CommentRules, FileRules, Formulas, Num, PruneRules, SyllableRules, SyntaxRules, TextRules,
};

#[derive(Debug)]
pub struct Rules {
    pub comments: CommentRules,
    pub exit_failed: u8,
    pub files: FileRules,
    pub formulas: Formulas,
    pub prune: PruneRules,
    pub rounding_scale: Num,
    pub syllables: SyllableRules,
    pub syntax: SyntaxRules,
    pub text: TextRules,
}
