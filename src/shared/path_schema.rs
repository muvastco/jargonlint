use crate::model::PathRuleSet;
use crate::model::{NameSet, PathConfig};
use crate::shared::anchored_schema::AnchoredSchema;
use crate::shared::name_case_schema::NameCaseSchema;
use crate::shared::name_rule_schema::NameRuleSchema;
use crate::shared::name_scope_schema::NameScopeSchema;
use crate::shared::name_set_schema::NameSetSchema;
use crate::shared::name_style_schema::NameStyleSchema;
use crate::shared::pattern_schema::PatternSchema;
use crate::shared::portability_schema::PortabilitySchema;
use crate::shared::portable_rules_schema::PortableRulesSchema;
use crate::shared::{Pattern, Str};
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PathSchema {
    check: Vec<Box<str>>,
    ends: HashMap<Box<str>, NameRuleSchema>,
    files: Option<NameRuleSchema>,
    folders: Option<NameRuleSchema>,
    forbid: Vec<Box<str>>,
    r#in: HashMap<Box<str>, NameScopeSchema>,
    portable: Vec<PortabilitySchema>,
    presets: Vec<Box<str>>,
    sigils: Vec<AnchoredSchema>,
    skip: Vec<Box<str>>,
    word_kinds: Vec<Box<str>>,
    cases: HashMap<Box<str>, NameCaseSchema>,
    dot: Box<str>,
    either: Box<str>,
    kinds_of: HashMap<Box<str>, Vec<Box<str>>>,
    known_names: Vec<Box<str>>,
    limits: PortableRulesSchema,
    preset: HashMap<Box<str>, NameSetSchema>,
    probe: Vec<Box<str>>,
    short_words: HashMap<Box<str>, Box<str>>,
    skip_names: Vec<Box<str>>,
    slash: Box<str>,
    styles: HashMap<Box<str>, NameStyleSchema>,
    word: PatternSchema,
    kind_letters: HashMap<Box<str>, Box<str>>,
    word_sets: HashMap<Box<str>, Vec<Box<str>>>,
}

impl PathSchema {
    pub(crate) fn into_path(self) -> (PathConfig, PathRuleSet) {
        let rules = {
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
                portable: self.limits.into_portable_rules(),
                presets: self
                    .preset
                    .into_iter()
                    .map(|(name, set)| (Str::from(name), set.into_name_set()))
                    .collect(),
                probe: self.probe.iter().map(|word| Str::lowercase(word)).collect(),
                short_words: self
                    .short_words
                    .iter()
                    .map(|(short, full)| (Str::lowercase(short), Str::lowercase(full)))
                    .collect(),
                skip: self.skip_names.into_iter().map(Str::from).collect(),
                slash: Str::from(self.slash),
                styles: self
                    .styles
                    .into_iter()
                    .map(|(name, style)| (Str::from(name), style.into_name_style()))
                    .collect(),
                word: Pattern::from(self.word),
                word_kinds: self
                    .kind_letters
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
        };
        let config = {
            PathConfig {
                check: self.check.into_iter().map(Str::from).collect(),
                portable: self
                    .portable
                    .into_iter()
                    .map(PortabilitySchema::into_portability)
                    .collect(),
                presets: self.presets.into_iter().map(Str::from).collect(),
                set: NameSet {
                    paths: NameScopeSchema::paths(self.r#in),
                    scope: NameScopeSchema::scope(
                        self.ends,
                        (self.files, self.folders),
                        Vec::with_capacity(usize::MIN),
                        self.forbid,
                        self.sigils,
                    ),
                },
                skip: self.skip.into_iter().map(Str::from).collect(),
                word_kinds: self
                    .word_kinds
                    .iter()
                    .map(|kind| Str::lowercase(kind))
                    .collect(),
            }
        };
        (config, rules)
    }
}
