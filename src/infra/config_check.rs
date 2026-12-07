use garde::Validate;

use crate::infra::Cause;
use crate::infra::comments_check::CommentsCheck;
use crate::infra::grade_check::GradeCheck;
use crate::infra::output_check::OutputCheck;
use crate::infra::rules_check::RulesCheck;
use crate::infra::skip_check::SkipCheck;
use crate::infra::words_check::WordsCheck;
use crate::model::{AppError, Config, RunError};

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
            words: WordsCheck::new(&config.words),
        }
        .validate()
        .map_err(|report| RunError::Invalid {
            source: Cause(Box::new(report)),
        })
    }
}
