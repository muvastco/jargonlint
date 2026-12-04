use jargonlint::{ArboriumParser, Lint, Str};

use super::{Miss, kind, word_kinds};

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Divergence {
    language: Box<str>,
    node: Box<str>,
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

    pub fn proven(&self, [ours, oracle]: [&Lint; 2]) -> Option<bool> {
        let find = |lint| {
            word_kinds(lint, &self.path, &self.text)
                .into_iter()
                .find(|(_line, word, _kind)| *word == self.word.as_ref())
                .map(|(_line, _word, found)| found)
        };
        let at = self.text.find(self.word.as_ref())?;
        let node = ArboriumParser::for_language(&self.language)?
            .nodes(&self.text, &[(at, at + self.word.len())])?
            .into_iter()
            .next()
            .flatten();
        Some(
            find(ours) == kind(&self.ours)
                && find(oracle) == kind(&self.oracle)
                && node.as_deref() == Some(self.node.as_ref()),
        )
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
