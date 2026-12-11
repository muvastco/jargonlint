use crate::model::{Format, Input};

#[derive(Debug)]
pub struct TermRequest {
    pub input: Input,
    pub format: Option<Format>,
}
