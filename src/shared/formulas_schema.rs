use serde::Deserialize;

use crate::model::FormulaConfig;
use crate::shared::num_schema::NumSchema;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct FormulasSchema {
    ari_letters: NumSchema,
    ari_offset: NumSchema,
    ari_words: NumSchema,
    coleman_letters: NumSchema,
    coleman_offset: NumSchema,
    coleman_words: NumSchema,
    fog_weight: NumSchema,
    kincaid_offset: NumSchema,
    kincaid_syllables: NumSchema,
    kincaid_words: NumSchema,
    min_words: usize,
    percent: NumSchema,
    polysyllable: usize,
    smog_offset: NumSchema,
    smog_sample: NumSchema,
    smog_weight: NumSchema,
}

impl FormulasSchema {
    pub(crate) const fn into_formulas(self) -> FormulaConfig {
        FormulaConfig {
            ari_letters: self.ari_letters.into_num(),
            ari_offset: self.ari_offset.into_num(),
            ari_words: self.ari_words.into_num(),
            coleman_letters: self.coleman_letters.into_num(),
            coleman_offset: self.coleman_offset.into_num(),
            coleman_words: self.coleman_words.into_num(),
            fog_weight: self.fog_weight.into_num(),
            kincaid_offset: self.kincaid_offset.into_num(),
            kincaid_syllables: self.kincaid_syllables.into_num(),
            kincaid_words: self.kincaid_words.into_num(),
            min_words: self.min_words,
            percent: self.percent.into_num(),
            polysyllable: self.polysyllable,
            smog_offset: self.smog_offset.into_num(),
            smog_sample: self.smog_sample.into_num(),
            smog_weight: self.smog_weight.into_num(),
        }
    }
}
