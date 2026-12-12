use garde::Validate;

use crate::model::{AppError, Config, RunError};
use crate::shared::Cause;
use crate::shared::comments_check::CommentsCheck;
use crate::shared::files_check::FilesCheck;
use crate::shared::formulas_check::FormulasCheck;
use crate::shared::grade_check::GradeCheck;
use crate::shared::name_rules_check::NameRulesCheck;
use crate::shared::output_check::OutputCheck;
use crate::shared::prune_check::PruneCheck;
use crate::shared::skip_check::SkipCheck;
use crate::shared::syllables_check::SyllablesCheck;
use crate::shared::syntax_check::SyntaxCheck;
use crate::shared::words_check::WordsCheck;

#[derive(Debug, Validate)]
pub struct ConfigCheck {
    #[garde(dive)]
    comments: CommentsCheck,
    #[garde(dive)]
    files: FilesCheck,
    #[garde(dive)]
    formulas: FormulasCheck,
    #[garde(dive)]
    grade: GradeCheck,
    #[garde(dive)]
    output: OutputCheck,
    #[garde(dive)]
    path: NameRulesCheck,
    #[garde(dive)]
    prune: PruneCheck,
    #[garde(dive)]
    skip: SkipCheck,
    #[garde(dive)]
    syllables: SyllablesCheck,
    #[garde(dive)]
    syntax: SyntaxCheck,
    #[garde(range(max = 1024))]
    threads: usize,
    #[garde(dive)]
    words: WordsCheck,
}

impl ConfigCheck {
    pub fn run(config: &Config) -> AppError<()> {
        Self {
            comments: CommentsCheck::new(&config.comments),
            files: FilesCheck::new(&config.rules.files),
            formulas: FormulasCheck::new(&config.rules.formulas),
            grade: GradeCheck::new(&config.grade, &config.rules.rounding_scale),
            output: OutputCheck::new(&config.output),
            path: NameRulesCheck::new(&config.rules.path),
            prune: PruneCheck::new(&config.rules.prune),
            skip: SkipCheck::new(&config.skip),
            syllables: SyllablesCheck::new(&config.rules.syllables),
            syntax: SyntaxCheck::new(&config.syntax, &config.rules.syntax),
            threads: config.threads.get(),
            words: WordsCheck::new(&config.words, &config.rules.words),
        }
        .validate()
        .map_err(|report| RunError::Invalid {
            source: Cause(Box::new(report)),
        })
    }
}
