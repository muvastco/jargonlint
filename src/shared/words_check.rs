use garde::Validate;

use crate::model::WordConfig;
use crate::shared::Str;

#[derive(Debug, Validate)]
pub(crate) struct WordsCheck {
    #[garde(custom(|both: &Option<Str>, _context: &()| both.as_ref().map_or_else(
        || Ok(()),
        |word| Err(garde::Error::new(format_args!("has \"{word}\" in terms too"))),
    )))]
    common: Option<Str>,
    #[garde(range(min = 1))]
    skip_longer_than: usize,
}

impl WordsCheck {
    pub(crate) fn new(words: &WordConfig) -> Self {
        Self {
            common: words
                .terms
                .iter()
                .find(|term| {
                    words
                        .common
                        .iter()
                        .any(|word| word.eq_ignore_ascii_case(term))
                })
                .map(|term| Str::from(term.as_ref())),
            skip_longer_than: words.skip_longer_than,
        }
    }
}
