use serde::Deserialize;

use crate::infra::comment_rules_schema::CommentRulesSchema;
use crate::infra::file_rules_schema::FileRulesSchema;
use crate::infra::formulas_schema::FormulasSchema;
use crate::infra::name_rules_schema::NameRulesSchema;
use crate::infra::num_schema::NumSchema;
use crate::infra::prune_rules_schema::PruneRulesSchema;
use crate::infra::syllable_rules_schema::SyllableRulesSchema;
use crate::infra::syntax_rules_schema::SyntaxRulesSchema;
use crate::infra::text_rules_schema::TextRulesSchema;
use crate::model::{RuleSet, Str};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RulesSchema<Parser> {
    comments: CommentRulesSchema,
    exit_failed: u8,
    files: FileRulesSchema,
    formulas: FormulasSchema,
    path: NameRulesSchema,
    prune: PruneRulesSchema,
    rounding_scale: NumSchema,
    syllables: SyllableRulesSchema,
    syntax: SyntaxRulesSchema<Parser>,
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
            words: self.words.into_text_rules(),
        }
    }
}
