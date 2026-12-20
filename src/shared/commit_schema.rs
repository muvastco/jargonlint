use serde::Deserialize;

use crate::model::CommitConfig;
use crate::shared::pattern_schema::PatternSchema;
use crate::shared::{Pattern, Str};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CommitSchema {
    check: Vec<Box<str>>,
    description: PatternSchema,
    file: Box<str>,
    log: Vec<Box<str>>,
    max_subject_chars: usize,
    require_scope: bool,
    scope: PatternSchema,
    scopes: Vec<Box<str>>,
    skip: PatternSchema,
    strip: Vec<PatternSchema>,
    subject: PatternSchema,
    suffix: PatternSchema,
    types: Vec<Box<str>>,
}

impl CommitSchema {
    pub(crate) fn into_commit(self) -> CommitConfig {
        CommitConfig {
            check: self.check.into_iter().map(Str::from).collect(),
            description: Pattern::from(self.description),
            file: Str::from(self.file),
            log: self.log.into_iter().map(Str::from).collect(),
            max_subject_chars: self.max_subject_chars,
            require_scope: self.require_scope,
            scope: Pattern::from(self.scope),
            scopes: self.scopes.into_iter().map(Str::from).collect(),
            skip: Pattern::from(self.skip),
            strip: self.strip.into_iter().map(Pattern::from).collect(),
            subject: Pattern::from(self.subject),
            suffix: Pattern::from(self.suffix),
            types: self.types.into_iter().map(Str::from).collect(),
        }
    }
}
