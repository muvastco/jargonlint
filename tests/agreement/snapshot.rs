use core::fmt::Write as _;
use std::collections::BTreeMap;
use std::fs;

use jargonlint::{SpanKind, Str, StrBuf};

use super::{kind, name};

#[derive(Debug, serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct Fixture {
    pub path: Box<str>,
    pub words: Box<str>,
}

impl Fixture {
    pub fn decode(&self) -> Option<Vec<Word<'_>>> {
        self.words
            .lines()
            .map(|row| {
                let mut parts = row.split(' ');
                let line = parts.next()?.parse().ok()?;
                let word = parts.next()?;
                let found = kind(parts.next()?)?;
                Some((line, word, found))
            })
            .collect()
    }

    pub fn encode(path: &str, words: &[Word<'_>]) -> Self {
        let mut out = StrBuf::new();
        for (line, word, found) in words {
            let _written = writeln!(out, "{line} {word} {}", name(*found));
        }
        Self {
            path: Box::from(path),
            words: Box::from(out.take().as_ref()),
        }
    }
}

#[derive(Debug, serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct Snapshot {
    pub fixture: Vec<Fixture>,
    pub oracle: Box<str>,
}

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub path: Box<str>,
    pub spans: Vec<(usize, usize, Box<str>)>,
}

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sources {
    pub file: Vec<Source>,
    pub oracle: Box<str>,
}

impl Sources {
    pub fn spans(&self) -> BTreeMap<&str, &Spans> {
        self.file
            .iter()
            .map(|each| (each.path.as_ref(), each.spans.as_slice()))
            .collect()
    }
}

pub type Spans = [(usize, usize, Box<str>)];
pub type Word<'text> = (usize, &'text str, Option<SpanKind>);

fn read(path: &str) -> Option<Str> {
    Str::from_utf8(fs::read(path).ok()?).ok()
}

pub fn snapshot(language: &str) -> Option<Snapshot> {
    toml::from_str(&read(snapshot_path(language).as_ref())?).ok()
}

pub fn snapshot_path(language: &str) -> Str {
    let mut path = StrBuf::new();
    let _written = write!(path, "tests/fixtures/spec/{language}.toml");
    path.take()
}

pub fn sources(language: &str) -> Option<Option<Sources>> {
    let mut path = StrBuf::new();
    let _written = write!(path, "tests/fixtures/spec/sources/{language}.toml");
    read(path.take().as_ref()).map_or(Some(None), |text| toml::from_str(&text).ok().map(Some))
}
