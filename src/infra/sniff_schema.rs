use serde::Deserialize;

use crate::infra::pattern_schema::PatternSchema;
use crate::models::{Sniff, Str};

#[derive(Deserialize)]
pub(crate) struct SniffSchema(
    PatternSchema,
    Box<str>,
    #[serde(default)] Option<PatternSchema>,
);

impl SniffSchema {
    pub(crate) fn into_sniff(self) -> Sniff {
        let Self(find, parser, unless) = self;
        Sniff {
            find: find.into_pattern(),
            parser: Str::from(parser),
            unless: unless.map(PatternSchema::into_pattern),
        }
    }
}
