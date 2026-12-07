use phf::Map;

use crate::model::Str;

#[derive(Debug)]
pub struct Dictionary(Map<&'static str, u8>);

impl Dictionary {
    pub fn entries(&self) -> impl Iterator<Item = (&'static str, usize)> + '_ {
        self.0
            .entries()
            .map(|(&word, &index)| (word, usize::from(index)))
    }

    pub fn lookup(&self, word: &str) -> Option<usize> {
        let found = if word.is_ascii() && !word.bytes().any(|byte| byte.is_ascii_uppercase()) {
            self.0.get(word)
        } else {
            self.0.get(Str::lowercase(word).as_ref())
        };
        found.map(|&count| usize::from(count))
    }

    pub(crate) const fn new(
        key: u64,
        disps: &'static [(u32, u32)],
        entries: &'static [(&'static str, u8)],
    ) -> Self {
        Self(Map {
            key,
            disps,
            entries,
        })
    }
}
