use crate::model::PartsOfSpeech;

#[derive(Clone, Copy, Debug)]
pub struct PosLookup(pub &'static PartsOfSpeech);

impl PosLookup {
    pub fn entries(self) -> impl Iterator<Item = (&'static str, &'static str)> {
        self.0
            .dictionary
            .entries()
            .filter_map(move |(word, index)| Some((word, *self.0.labels.get(index)?)))
    }

    pub fn letters(self, word: &str) -> Option<&'static str> {
        self.0.labels.get(self.0.dictionary.lookup(word)?).copied()
    }
}
