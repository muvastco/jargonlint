use serde::Deserialize;

use crate::model::Sniff;
use crate::shared::Str;
use crate::shared::sniff_pattern_schema::SniffPatternSchema;

#[derive(Deserialize)]
pub(crate) struct SniffSchema(
    SniffPatternSchema,
    Box<str>,
    #[serde(default)] Option<SniffPatternSchema>,
);

impl SniffSchema {
    pub(crate) fn into_sniff(self) -> Sniff {
        let Self(find, parser, unless) = self;
        Sniff {
            find: find.into_sniff_pattern(),
            parser: Str::from(parser),
            unless: unless.map(SniffPatternSchema::into_sniff_pattern),
        }
    }
}
