use crate::shared::Dictionary;

#[derive(Debug)]
pub struct PartsOfSpeech {
    pub dictionary: Dictionary,
    pub labels: &'static [&'static str],
}
