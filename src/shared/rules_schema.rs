use serde::Deserialize;

use crate::model::RuleSet;
use crate::shared::Str;
use crate::shared::comment_rules_schema::CommentRulesSchema;
use crate::shared::file_rules_schema::FileRulesSchema;
use crate::shared::formulas_schema::FormulasSchema;
use crate::shared::num_schema::NumSchema;
use crate::shared::path_rules_schema::PathRulesSchema;
use crate::shared::prune_rules_schema::PruneRulesSchema;
use crate::shared::syllable_rules_schema::SyllableRulesSchema;
use crate::shared::syntax_rules_schema::SyntaxRulesSchema;
use crate::shared::term_rules_schema::TermRulesSchema;
use crate::shared::text_rules_schema::TextRulesSchema;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RulesSchema<Parser> {
    comments: CommentRulesSchema,
    exit_failed: u8,
    files: FileRulesSchema,
    formulas: FormulasSchema,
    path: PathRulesSchema,
    prune: PruneRulesSchema,
    rounding_scale: NumSchema,
    syllables: SyllableRulesSchema,
    syntax: SyntaxRulesSchema<Parser>,
    terms: TermRulesSchema,
    words: TextRulesSchema,
}

impl<Parser> RulesSchema<Parser> {
    pub(crate) fn into_rules(self, text: fn(&Parser) -> Option<Str>) -> RuleSet {
        RuleSet {
            comments: self.comments.into_comment_rules(),
            exit_failed: self.exit_failed,
            files: self.files.into_file_rules(),
            formulas: self.formulas.into_formulas(),
            path: self.path.into_name_rules(),
            prune: self.prune.into_prune_rules(),
            rounding_scale: self.rounding_scale.into_num(),
            syllables: self.syllables.into_syllable_rules(),
            syntax: self.syntax.into_syntax_rules(text),
            terms: self.terms.into_term_rules(),
            words: self.words.into_text_rules(),
        }
    }
}
