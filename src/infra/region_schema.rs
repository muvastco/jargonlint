use serde::Deserialize;

use crate::infra::pattern_schema::PatternSchema;
use crate::models::{Region, Str};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RegionSchema {
    #[serde(default)]
    close: Box<str>,
    #[serde(default)]
    embed: Box<str>,
    escape: Option<Box<str>>,
    #[serde(default)]
    escapes: Vec<Box<str>>,
    follow: Option<PatternSchema>,
    #[serde(default)]
    groups: Vec<Box<str>>,
    hole: Option<Box<str>>,
    holes: Option<PatternSchema>,
    #[serde(default)]
    indent: bool,
    inner: Option<PatternSchema>,
    interpolate: Option<Box<str>>,
    #[serde(default)]
    line: bool,
    #[serde(default)]
    nest: bool,
    open: PatternSchema,
    scope: Option<Box<str>>,
    token: Option<Box<str>>,
    words: Option<Box<str>>,
}

impl RegionSchema {
    pub(crate) fn index(tokens: &[Box<str>], name: &str) -> Result<usize, Str> {
        tokens
            .iter()
            .position(|token| token.as_ref() == name)
            .ok_or_else(|| Str::from(name))
    }

    pub(crate) fn into_region(self, tokens: &[Box<str>]) -> Result<Region, Str> {
        let lookup = |name: Option<Box<str>>| {
            name.map_or(Ok(None), |name| Self::index(tokens, &name).map(Some))
        };
        Ok(Region {
            close: Str::from(self.close),
            embed: Str::from(self.embed),
            escape: self.escape.map(Str::from),
            escapes: self.escapes.into_iter().map(Str::from).collect(),
            follow: self.follow.map(PatternSchema::into_pattern),
            groups: self
                .groups
                .iter()
                .map(|name| Self::index(tokens, name))
                .collect::<Result<Vec<usize>, Str>>()?,
            hole: lookup(self.hole)?,
            holes: self.holes.map(PatternSchema::into_pattern),
            indent: self.indent,
            inner: self.inner.map(PatternSchema::into_pattern),
            interpolate: self.interpolate.map(Str::from),
            line: self.line,
            nest: self.nest,
            open: self.open.into_pattern(),
            scope: lookup(self.scope)?,
            token: lookup(self.token)?,
            words: lookup(self.words)?,
        })
    }
}
