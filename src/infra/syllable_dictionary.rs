use phf::Map;

use crate::models::Str;

#[derive(Debug)]
pub struct SyllableDictionary(pub Map<&'static str, u8>);

impl SyllableDictionary {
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
