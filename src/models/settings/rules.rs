use crate::models::{FileRules, Formulas, Num, PruneRules, SyllableRules, SyntaxRules, TextRules};

#[derive(Debug)]
pub struct Rules {
    pub exit_failed: u8,
    pub files: FileRules,
    pub formulas: Formulas,
    pub prune: PruneRules,
    pub rounding_scale: Num,
    pub syllables: SyllableRules,
    pub syntax: SyntaxRules,
    pub text: TextRules,
}
