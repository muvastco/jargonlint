use crate::shared::Num;

#[derive(Debug)]
pub struct FormulaConfig {
    pub ari_letters: Num,
    pub ari_offset: Num,
    pub ari_words: Num,
    pub coleman_letters: Num,
    pub coleman_offset: Num,
    pub coleman_words: Num,
    pub fog_weight: Num,
    pub kincaid_offset: Num,
    pub kincaid_syllables: Num,
    pub kincaid_words: Num,
    pub min_words: usize,
    pub percent: Num,
    pub polysyllable: usize,
    pub smog_offset: Num,
    pub smog_sample: Num,
    pub smog_weight: Num,
}
