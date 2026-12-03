use crate::models::Format;

#[derive(Debug)]
pub struct Output {
    pub cut_quotes_longer_than: usize,
    pub format: Format,
}
