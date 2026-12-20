use crate::shared::Str;

#[derive(Debug)]
pub struct SymbolConfig {
    pub allowed: Vec<char>,
    pub check: Vec<Str>,
}
