use core::num::NonZeroUsize;

use serde::Deserialize;

use crate::model::Config;
use crate::shared::Str;
use crate::shared::comments_schema::CommentsSchema;
use crate::shared::files_schema::FilesSchema;
use crate::shared::formulas_schema::FormulasSchema;
use crate::shared::git_schema::GitSchema;
use crate::shared::grade_schema::GradeSchema;
use crate::shared::output_schema::OutputSchema;
use crate::shared::path_schema::PathSchema;
use crate::shared::pick_schema::PickSchema;
use crate::shared::prune_schema::PruneSchema;
use crate::shared::skip_schema::SkipSchema;
use crate::shared::syllables_schema::SyllablesSchema;
use crate::shared::symbols_schema::SymbolsSchema;
use crate::shared::syntax_schema::SyntaxSchema;
use crate::shared::terms_schema::TermsSchema;
use crate::shared::words_schema::WordsSchema;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ConfigSchema<Parser> {
    comments: CommentsSchema,
    files: FilesSchema,
    formulas: FormulasSchema,
    git: GitSchema,
    grade: GradeSchema,
    name: PickSchema,
    output: OutputSchema,
    path: PathSchema,
    prune: PruneSchema,
    skip: SkipSchema,
    syllables: SyllablesSchema,
    symbols: SymbolsSchema,
    syntax: SyntaxSchema<Parser>,
    terms: TermsSchema,
    text: PickSchema,
    threads: NonZeroUsize,
    words: WordsSchema,
}

impl<Parser> ConfigSchema<Parser> {
    pub(crate) fn into_config(self, text: fn(&Parser) -> Option<Str>) -> Config {
        Config {
            comments: self.comments.into_comments(),
            files: self.files.into_files(),
            formulas: self.formulas.into_formulas(),
            git: self.git.into_git(),
            grade: self.grade.into_grade(),
            name: self.name.into_pick(),
            output: self.output.into_output(),
            path: self.path.into_path(),
            prune: self.prune.into_prune(),
            skip: self.skip.into_skip(),
            syllables: self.syllables.into_syllables(),
            symbols: self.symbols.into_symbols(),
            syntax: self.syntax.into_syntax(text),
            terms: self.terms.into_terms(),
            text: self.text.into_pick(),
            threads: self.threads,
            words: self.words.into_words(),
        }
    }
}
