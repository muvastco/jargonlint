use crate::model::{Format, Input};
use crate::shared::Str;

#[derive(Debug)]
pub struct BranchRequest {
    pub format: Option<Format>,
    pub input: Input,
    pub name: Option<Str>,
}
