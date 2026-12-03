use garde::Validate;
use garde::rules::length::HasSimpleLength;

use crate::models::{AppError, Cause, Config, RunError};

impl Config {
    pub fn check(&self) -> AppError<()> {
        ConfigCheck::from(self)
            .validate()
            .map_err(|report| RunError::Invalid {
                source: Cause(Box::new(report)),
            })
    }
}

#[derive(Validate)]
pub(crate) struct ConfigCheck {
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

impl From<&Config> for ConfigCheck {
    fn from(config: &Config) -> Self {
        Self {
            files: FilesCheck {
                skip_larger_than_bytes: config.files.skip_larger_than_bytes,
                skip_smaller_than_bytes: config.files.skip_smaller_than_bytes,
            },
            output: OutputCheck {
                cut_quotes_longer_than: config.output.cut_quotes_longer_than,
            },
            readability: ReadabilityCheck {
                formulas_over_grade: config.readability.formulas_over_grade,
                max_file_bytes: config.readability.max_file_bytes,
                max_words: config.readability.max_words,
            },
            rules: RulesCheck {
                formulas: FormulasCheck {
                    min_words: config.rules.formulas.min_words,
                    polysyllable: config.rules.formulas.polysyllable,
                    smog_sample: config.rules.formulas.smog_sample.0,
                },
                prune: PruneCheck {
                    suffixes: Length(config.rules.prune.suffixes.len()),
                },
                rounding_scale: config.rules.rounding_scale.0,
                syllables: SyllablesCheck {
                    min_per_word: config.rules.syllables.min_per_word,
                    vowels: Length(config.rules.syllables.vowels.len()),
                },
                text: TextCheck {
                    sentence_ends: Length(config.rules.text.sentence_ends.0.len()),
                },
            },
            words: WordsCheck {
                skip_longer_than: config.words.skip_longer_than,
            },
        }
    }
}

#[derive(Validate)]
struct FilesCheck {
    #[garde(range(min = 1))]
    skip_larger_than_bytes: u64,
    #[garde(range(min = 1))]
    skip_smaller_than_bytes: u64,
}

#[derive(Validate)]
struct FormulasCheck {
    #[garde(range(min = 1))]
    min_words: usize,
    #[garde(range(min = 1))]
    polysyllable: usize,
    #[garde(range(min = 0.0_f64))]
    smog_sample: f64,
}

struct Length(usize);

impl HasSimpleLength for Length {
    fn length(&self) -> usize {
        self.0
    }
}

#[derive(Validate)]
struct OutputCheck {
    #[garde(range(min = 1))]
    cut_quotes_longer_than: usize,
}

#[derive(Validate)]
struct PruneCheck {
    #[garde(length(min = 1))]
    suffixes: Length,
}

#[derive(Validate)]
struct ReadabilityCheck {
    #[garde(range(min = 1, max = 5))]
    formulas_over_grade: usize,
    #[garde(range(min = 1))]
    max_file_bytes: usize,
    #[garde(range(min = 1))]
    max_words: usize,
}

#[derive(Validate)]
struct RulesCheck {
    #[garde(dive)]
    formulas: FormulasCheck,
    #[garde(dive)]
    prune: PruneCheck,
    #[garde(range(min = 1.0_f64))]
    rounding_scale: f64,
    #[garde(dive)]
    syllables: SyllablesCheck,
    #[garde(dive)]
    text: TextCheck,
}

#[derive(Validate)]
struct SyllablesCheck {
    #[garde(range(min = 1))]
    min_per_word: usize,
    #[garde(length(min = 1))]
    vowels: Length,
}

#[derive(Validate)]
struct TextCheck {
    #[garde(length(min = 1))]
    sentence_ends: Length,
}

#[derive(Validate)]
struct WordsCheck {
    #[garde(range(min = 1))]
    skip_longer_than: usize,
}
