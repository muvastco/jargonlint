use crate::shared::Str;

#[derive(Debug)]
pub struct Binding {
    pub breaks: bool,
    pub field: Str,
    pub field_at: usize,
    pub lead: Str,
    pub lead_at: usize,
    pub line: usize,
    pub owner: Str,
    pub suffix: Vec<Str>,
}
