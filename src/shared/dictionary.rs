use phf_shared::{get_index, hash};

use crate::shared::Str;

#[derive(Debug)]
pub struct Dictionary {
    disps: &'static [(u32, u32)],
    entries: &'static [(u32, u8, u8)],
    key: u64,
    words: &'static str,
}

impl Dictionary {
    pub fn entries(&self) -> impl Iterator<Item = (&'static str, usize)> + '_ {
        self.entries
            .iter()
            .filter_map(|&(start, len, value)| Some((self.word(start, len)?, usize::from(value))))
    }

    fn find(&self, word: &str) -> Option<usize> {
        let &(_start, _len, value) = self.entries.get(self.position(word)?)?;
        Some(usize::from(value))
    }

    pub fn lookup(&self, word: &str) -> Option<usize> {
        if word.is_ascii() && !word.bytes().any(|byte| byte.is_ascii_uppercase()) {
            self.find(word)
        } else {
            self.find(Str::lowercase(word).as_ref())
        }
    }

    pub(crate) const fn new(
        key: u64,
        disps: &'static [(u32, u32)],
        entries: &'static [(u32, u8, u8)],
        words: &'static str,
    ) -> Self {
        Self {
            disps,
            entries,
            key,
            words,
        }
    }

    pub fn position(&self, word: &str) -> Option<usize> {
        if self.disps.is_empty() {
            return None;
        }
        let index = get_index(&hash(word, &self.key), self.disps, self.entries.len());
        let index = usize::try_from(index).ok()?;
        let &(start, len, _value) = self.entries.get(index)?;
        (self.word(start, len)? == word).then_some(index)
    }

    fn word(&self, start: u32, len: u8) -> Option<&'static str> {
        let start = usize::try_from(start).ok()?;
        self.words.get(start..start.checked_add(usize::from(len))?)
    }
}
