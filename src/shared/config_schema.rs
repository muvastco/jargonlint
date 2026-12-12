use core::num::NonZeroUsize;

use serde::Deserialize;

use crate::model::{Config, RuleSet};
use crate::shared::Str;
use crate::shared::comments_schema::CommentsSchema;
use crate::shared::file_rules_schema::FileRulesSchema;
use crate::shared::formulas_schema::FormulasSchema;
use crate::shared::grade_schema::GradeSchema;
use crate::shared::output_schema::OutputSchema;
use crate::shared::path_schema::PathSchema;
use crate::shared::pick_schema::PickSchema;
use crate::shared::prune_rules_schema::PruneRulesSchema;
use crate::shared::skip_schema::SkipSchema;
use crate::shared::syllable_rules_schema::SyllableRulesSchema;
use crate::shared::symbols_schema::SymbolsSchema;
use crate::shared::syntax_schema::SyntaxSchema;
use crate::shared::term_rules_schema::TermRulesSchema;
use crate::shared::words_schema::WordsSchema;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ConfigSchema<Parser> {
    comments: CommentsSchema,
    files: FileRulesSchema,
    formulas: FormulasSchema,
    grade: GradeSchema,
    name: PickSchema,
    output: OutputSchema,
    path: PathSchema,
    prune: PruneRulesSchema,
    skip: SkipSchema,
    syllables: SyllableRulesSchema,
    symbols: SymbolsSchema,
    syntax: SyntaxSchema<Parser>,
    terms: TermRulesSchema,
    text: PickSchema,
    threads: NonZeroUsize,
    words: WordsSchema,
}

impl<Parser> ConfigSchema<Parser> {
    pub(crate) fn into_config(self, text: fn(&Parser) -> Option<Str>) -> Config {
        let (comments, comment_rules) = self.comments.into_comments();
        let (grade, rounding_scale) = self.grade.into_grade();
        let (output, exit_failed) = self.output.into_output();
        let (path, path_rules) = self.path.into_path();
        let (syntax, syntax_rules) = self.syntax.into_syntax(text);
        let (words, word_rules) = self.words.into_words();
        Config {
            comments,
            grade,
            name: self.name.into_pick(),
            output,
            path,
            rules: RuleSet {
                comments: comment_rules,
                exit_failed,
                files: self.files.into_file_rules(),
                formulas: self.formulas.into_formulas(),
                path: path_rules,
                prune: self.prune.into_prune_rules(),
                rounding_scale,
                syllables: self.syllables.into_syllable_rules(),
                syntax: syntax_rules,
                terms: self.terms.into_term_rules(),
                words: word_rules,
            },
            skip: self.skip.into_skip(),
            symbols: self.symbols.into_symbols(),
            syntax,
            text: self.text.into_pick(),
            threads: self.threads,
            words,
        }
    }
}
