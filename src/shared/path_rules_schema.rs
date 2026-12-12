use std::collections::HashMap;

use serde::Deserialize;

use crate::model::PathRuleSet;
use crate::shared::name_case_schema::NameCaseSchema;
use crate::shared::name_set_schema::NameSetSchema;
use crate::shared::name_style_schema::NameStyleSchema;
use crate::shared::pattern_schema::PatternSchema;
use crate::shared::portable_rules_schema::PortableRulesSchema;
use crate::shared::{Pattern, Str};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PathRulesSchema {
    cases: HashMap<Box<str>, NameCaseSchema>,
    dot: Box<str>,
    either: Box<str>,
    kinds_of: HashMap<Box<str>, Vec<Box<str>>>,
    known_names: Vec<Box<str>>,
    portable: PortableRulesSchema,
    presets: HashMap<Box<str>, NameSetSchema>,
    probe: Vec<Box<str>>,
    short_words: HashMap<Box<str>, Box<str>>,
    skip: Vec<Box<str>>,
    slash: Box<str>,
    styles: HashMap<Box<str>, NameStyleSchema>,
    word: PatternSchema,
    word_kinds: HashMap<Box<str>, Box<str>>,
    word_sets: HashMap<Box<str>, Vec<Box<str>>>,
}

impl PathRulesSchema {
    pub(crate) fn into_name_rules(self) -> PathRuleSet {
        PathRuleSet {
            cases: self
                .cases
                .into_iter()
                .map(|(name, case)| (Str::from(name), case.into_name_case()))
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
            known_names: self
                .known_names
                .iter()
                .map(|name| Str::lowercase(name))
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
            word: Pattern::from(self.word),
            word_kinds: self
                .word_kinds
                .iter()
                .map(|(name, letters)| (Str::lowercase(name), Str::lowercase(letters)))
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
