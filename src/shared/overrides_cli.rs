use clap::Args;

use crate::model::OverrideSet;
use crate::shared::Num;

#[derive(Debug, Args)]
pub(crate) struct OverridesCli {
    #[arg(
        long,
        value_name = "COUNT",
        help = "Cut quoted sentences to this many chars"
    )]
    cut_quotes_longer_than: Option<usize>,
    #[arg(
        long,
        value_name = "COUNT",
        help = "Formulas over the grade that make a hit"
    )]
    formulas_over_grade: Option<usize>,
    #[arg(
        long,
        value_name = "GRADE",
        help = "Top reading grade a sentence may have"
    )]
    max_grade: Option<Num>,
    #[arg(long, value_name = "COUNT", help = "Skip sentences with fewer words")]
    skip_sentences_shorter_than: Option<usize>,
    #[arg(long, value_name = "COUNT", help = "Skip words with more letters")]
    skip_words_longer_than: Option<usize>,
    #[arg(long, value_name = "COUNT", help = "Skip words with fewer letters")]
    skip_words_shorter_than: Option<usize>,
}

impl OverridesCli {
    pub(crate) const fn into_overrides(self) -> OverrideSet {
        OverrideSet {
            cut_quotes_longer_than: self.cut_quotes_longer_than,
            formulas_over_grade: self.formulas_over_grade,
            max_grade: self.max_grade,
            skip_sentences_shorter_than: self.skip_sentences_shorter_than,
            skip_words_longer_than: self.skip_words_longer_than,
            skip_words_shorter_than: self.skip_words_shorter_than,
        }
    }
}
