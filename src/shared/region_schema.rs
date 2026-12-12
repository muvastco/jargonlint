use serde::Deserialize;

use crate::model::{AppError, Region, RunError};
use crate::shared::hole_schema::HoleSchema;
use crate::shared::pattern_schema::PatternSchema;
use crate::shared::{Pattern, Str};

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
    hole: Option<HoleSchema>,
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

    pub(crate) fn into_region(self, language: &str, tokens: &[Box<str>]) -> AppError<Region> {
        let token = |token: Str| RunError::Token {
            language: Str::from(language),
            token,
        };
        let lookup = |name: Option<Box<str>>| {
            name.map_or(Ok(None), |name| Self::index(tokens, &name).map(Some))
                .map_err(token)
        };
        let (names, each) = self
            .hole
            .map_or_else(Default::default, HoleSchema::into_names);
        let holes = self.holes.map(Pattern::from);
        let fits = holes
            .as_ref()
            .is_some_and(|holes| holes.group_count() == names.len())
            && self.interpolate.is_none();
        if each && !fits {
            return Err(RunError::Hole {
                language: Str::from(language),
                open: Str::from(self.open.0.text()),
            });
        }
        Ok(Region {
            close: Str::from(self.close),
            embed: Str::from(self.embed),
            escape: self.escape.map(Str::from),
            escapes: self.escapes.into_iter().map(Str::from).collect(),
            follow: self.follow.map(Pattern::from),
            groups: self
                .groups
                .iter()
                .map(|name| Self::index(tokens, name))
                .collect::<Result<Vec<usize>, Str>>()
                .map_err(token)?,
            hole: names
                .iter()
                .map(|name| Self::index(tokens, name))
                .collect::<Result<Vec<usize>, Str>>()
                .map_err(token)?,
            holes,
            indent: self.indent,
            inner: self.inner.map(Pattern::from),
            interpolate: self.interpolate.map(Str::from),
            line: self.line,
            nest: self.nest,
            open: Pattern::from(self.open),
            scope: lookup(self.scope)?,
            token: lookup(self.token)?,
            words: lookup(self.words)?,
        })
    }
}
