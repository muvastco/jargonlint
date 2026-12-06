use jargonlint::{Lint, Str};

use super::{Miss, kind, word_kinds};

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Divergence {
    language: Box<str>,
    oracle: Box<str>,
    ours: Box<str>,
    path: Box<str>,
    text: Box<str>,
    word: Box<str>,
}

impl Divergence {
    pub fn language(&self) -> &str {
        &self.language
    }

    pub fn miss(&self) -> Option<Miss> {
        Some((
            Str::lowercase(&self.word),
            kind(&self.ours)?,
            kind(&self.oracle)?,
        ))
    }

    pub fn proven(&self, ours: &Lint) -> Option<bool> {
        let found = word_kinds(ours, &self.path, &self.text)?
            .into_iter()
            .find(|(_line, word, _kind)| *word == self.word.as_ref())
            .map(|(_line, _word, found)| found);
        Some(found == Some(kind(&self.ours)?))
    }

    pub fn word(&self) -> &str {
        &self.word
    }
}

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Divergences {
    divergence: Vec<Divergence>,
}

impl Divergences {
    pub fn into_list(self) -> Vec<Divergence> {
        self.divergence
    }
}
