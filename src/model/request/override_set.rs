use crate::shared::Num;

#[derive(Debug, Default)]
pub struct OverrideSet {
    pub cut_quotes_longer_than: Option<usize>,
    pub formulas_over_grade: Option<usize>,
    pub max_grade: Option<Num>,
    pub skip_sentences_shorter_than: Option<usize>,
    pub skip_words_longer_than: Option<usize>,
    pub skip_words_shorter_than: Option<usize>,
}
