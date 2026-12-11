use garde::Validate;

use crate::model::{AppError, Config, RunError};
use crate::shared::Cause;
use crate::shared::comments_check::CommentsCheck;
use crate::shared::grade_check::GradeCheck;
use crate::shared::join_check::JoinCheck;
use crate::shared::output_check::OutputCheck;
use crate::shared::rules_check::RulesCheck;
use crate::shared::skip_check::SkipCheck;
use crate::shared::words_check::WordsCheck;

#[derive(Debug, Validate)]
pub struct ConfigCheck {
    #[garde(dive)]
    comments: CommentsCheck,
    #[garde(dive)]
    grade: GradeCheck,
    #[garde(dive)]
    output: OutputCheck,
    #[garde(dive)]
    rules: RulesCheck,
    #[garde(dive)]
    skip: SkipCheck,
    #[garde(dive)]
    syntax: JoinCheck,
    #[garde(range(max = 1024))]
    threads: usize,
    #[garde(dive)]
    words: WordsCheck,
}

impl ConfigCheck {
    pub fn run(config: &Config) -> AppError<()> {
        Self {
            comments: CommentsCheck::new(&config.comments),
            grade: GradeCheck::new(&config.grade),
            output: OutputCheck::new(&config.output),
            rules: RulesCheck::new(&config.rules),
            skip: SkipCheck::new(&config.skip),
            syntax: JoinCheck::new(&config.syntax),
            threads: config.threads.get(),
            words: WordsCheck::new(&config.words),
        }
        .validate()
        .map_err(|report| RunError::Invalid {
            source: Cause(Box::new(report)),
        })
    }
}
