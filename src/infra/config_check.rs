use garde::Validate;

use crate::infra::Cause;
use crate::infra::comments_check::CommentsCheck;
use crate::infra::files_check::FilesCheck;
use crate::infra::output_check::OutputCheck;
use crate::infra::readability_check::ReadabilityCheck;
use crate::infra::rules_check::RulesCheck;
use crate::infra::words_check::WordsCheck;
use crate::models::{AppError, Config, RunError};

#[derive(Debug, Validate)]
pub struct ConfigCheck {
    #[garde(dive)]
    comments: CommentsCheck,
    #[garde(dive)]
    files: FilesCheck,
    #[garde(dive)]
    output: OutputCheck,
    #[garde(dive)]
    readability: ReadabilityCheck,
    #[garde(dive)]
    rules: RulesCheck,
    #[garde(dive)]
    words: WordsCheck,
}

impl ConfigCheck {
    pub fn run(config: &Config) -> AppError<()> {
        Self {
            comments: CommentsCheck::new(&config.comments),
            files: FilesCheck::new(&config.files),
            output: OutputCheck::new(&config.output),
            readability: ReadabilityCheck::new(&config.readability),
            rules: RulesCheck::new(&config.rules),
            words: WordsCheck::new(&config.words),
        }
        .validate()
        .map_err(|report| RunError::Invalid {
            source: Cause(Box::new(report)),
        })
    }
}
