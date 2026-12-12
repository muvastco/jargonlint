use crate::shared::Dictionary;

#[derive(Debug)]
pub struct PartsOfSpeech {
    dictionary: Dictionary,
    labels: &'static [&'static str],
}

impl PartsOfSpeech {
    pub fn entries(&self) -> impl Iterator<Item = (&'static str, &'static str)> + '_ {
        self.dictionary
            .entries()
            .filter_map(|(word, index)| Some((word, *self.labels.get(index)?)))
    }

    pub fn letters(&self, word: &str) -> Option<&'static str> {
        self.labels.get(self.dictionary.lookup(word)?).copied()
    }

    pub(crate) const fn new(dictionary: Dictionary, labels: &'static [&'static str]) -> Self {
        Self { dictionary, labels }
    }
}
