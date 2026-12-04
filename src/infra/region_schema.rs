use serde::Deserialize;

use crate::infra::pattern_schema::PatternSchema;
use crate::infra::scope_schema::ScopeSchema;
use crate::models::{Region, Str};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RegionSchema {
    #[serde(default)]
    close: Box<str>,
    embed: Option<Box<str>>,
    escape: Option<Box<str>>,
    #[serde(default)]
    groups: Vec<Box<str>>,
    hole: Option<Box<str>>,
    holes: Option<PatternSchema>,
    #[serde(default)]
    indent: bool,
    interpolate: Option<Box<str>>,
    #[serde(default)]
    line: bool,
    #[serde(default)]
    nest: bool,
    open: PatternSchema,
    #[serde(default)]
    scope: ScopeSchema,
    token: Option<Box<str>>,
    words: Option<Box<str>>,
}

impl RegionSchema {
    fn index(tokens: &[Box<str>], name: &str) -> Option<usize> {
        tokens.iter().position(|token| token.as_ref() == name)
    }

    pub(crate) fn into_region(self, tokens: &[Box<str>]) -> Option<Region> {
        let lookup = |name: Option<Box<str>>| {
            name.map_or(Some(None), |name| Self::index(tokens, &name).map(Some))
        };
        Some(Region {
            close: Str::from(self.close),
            embed: self.embed.map(Str::from),
            escape: self.escape.map(Str::from),
            groups: self
                .groups
                .iter()
                .map(|name| Self::index(tokens, name))
                .collect::<Option<Vec<usize>>>()?,
            hole: lookup(self.hole)?,
            holes: self.holes.map(PatternSchema::into_pattern),
            indent: self.indent,
            interpolate: self.interpolate.map(Str::from),
            line: self.line,
            nest: self.nest,
            open: self.open.into_pattern(),
            scope: self.scope.into_scope(),
            token: lookup(self.token)?,
            words: lookup(self.words)?,
        })
    }
}
