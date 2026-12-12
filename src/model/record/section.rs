use crate::shared::Str;

#[derive(Debug)]
pub struct Section {
    pub fits: bool,
    pub top: Str,
    pub words: Vec<(usize, Str)>,
}
