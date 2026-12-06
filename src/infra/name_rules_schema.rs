use std::collections::HashMap;

use serde::Deserialize;

use crate::infra::derived_tag_schema::DerivedTagSchema;
use crate::infra::name_case_schema::NameCaseSchema;
use crate::infra::name_set_schema::NameSetSchema;
use crate::infra::name_style_schema::NameStyleSchema;
use crate::infra::pattern_schema::PatternSchema;
use crate::infra::portable_rules_schema::PortableRulesSchema;
use crate::model::{NameRuleSet, Str};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct NameRulesSchema {
    cases: HashMap<Box<str>, NameCaseSchema>,
    derived: HashMap<Box<str>, DerivedTagSchema>,
    dot: Box<str>,
    either: Box<str>,
    kinds_of: HashMap<Box<str>, Vec<Box<str>>>,
    portable: PortableRulesSchema,
    presets: HashMap<Box<str>, NameSetSchema>,
    probe: Vec<Box<str>>,
    short_words: HashMap<Box<str>, Box<str>>,
    skip: Vec<Box<str>>,
    slash: Box<str>,
    styles: HashMap<Box<str>, NameStyleSchema>,
    word: PatternSchema,
    word_kinds: HashMap<Box<str>, Box<str>>,
    word_prefixes: Vec<Box<str>>,
    word_sets: HashMap<Box<str>, Vec<Box<str>>>,
}

impl NameRulesSchema {
    pub(crate) fn into_name_rules(self) -> NameRuleSet {
        NameRuleSet {
            cases: self
                .cases
                .into_iter()
                .map(|(name, case)| (Str::from(name), case.into_name_case()))
                .collect(),
            derived: self
                .derived
                .into_iter()
                .map(|(name, tag)| (Str::lowercase(&name), tag.into_derived_tag()))
                .collect(),
            dot: Str::from(self.dot),
            either: Str::from(self.either),
            kinds_of: self
                .kinds_of
                .iter()
                .map(|(word, kinds)| {
                    (
                        Str::lowercase(word),
                        kinds.iter().map(|kind| Str::lowercase(kind)).collect(),
                    )
                })
                .collect(),
            portable: self.portable.into_portable_rules(),
            presets: self
                .presets
                .into_iter()
                .map(|(name, set)| (Str::from(name), set.into_name_set()))
                .collect(),
            probe: self.probe.iter().map(|word| Str::lowercase(word)).collect(),
            short_words: self
                .short_words
                .iter()
                .map(|(short, full)| (Str::lowercase(short), Str::lowercase(full)))
                .collect(),
            skip: self.skip.into_iter().map(Str::from).collect(),
            slash: Str::from(self.slash),
            styles: self
                .styles
                .into_iter()
                .map(|(name, style)| (Str::from(name), style.into_name_style()))
                .collect(),
            word: self.word.into_pattern(),
            word_kinds: self
                .word_kinds
                .iter()
                .map(|(name, letters)| (Str::lowercase(name), Str::lowercase(letters)))
                .collect(),
            word_prefixes: self
                .word_prefixes
                .iter()
                .map(|prefix| Str::lowercase(prefix))
                .collect(),
            word_sets: self
                .word_sets
                .iter()
                .map(|(name, words)| {
                    (
                        Str::lowercase(name),
                        words.iter().map(|word| Str::lowercase(word)).collect(),
                    )
                })
                .collect(),
        }
    }
}
