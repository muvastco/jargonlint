use crate::models::Dictionary;

#[derive(Debug)]
pub struct PartsOfSpeech {
    dictionary: Dictionary,
    labels: &'static [&'static str],
}

impl PartsOfSpeech {
    pub fn letters(&self, word: &str) -> Option<&'static str> {
        self.labels.get(self.dictionary.lookup(word)?).copied()
    }

    pub(crate) const fn new(dictionary: Dictionary, labels: &'static [&'static str]) -> Self {
        Self { dictionary, labels }
    }
}
