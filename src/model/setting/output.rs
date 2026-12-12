use crate::model::Format;

#[derive(Debug)]
pub struct Output {
    pub cut_quotes_longer_than: usize,
    pub exit_failed: u8,
    pub format: Format,
}
