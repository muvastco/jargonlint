use crate::shared::Str;

#[derive(Debug)]
pub struct PickConfig {
    pub check: Vec<Str>,
    pub skip: Vec<Str>,
}
