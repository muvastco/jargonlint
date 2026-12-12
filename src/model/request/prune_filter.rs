use crate::shared::Str;

#[derive(Debug, Default)]
pub struct PruneFilter {
    pub max_count: Option<usize>,
    pub has_base: bool,
    pub longer_than: Option<usize>,
    pub more_syllables_than: Option<usize>,
    pub only_in: Vec<Str>,
    pub only_text: bool,
    pub words: Vec<Str>,
}
