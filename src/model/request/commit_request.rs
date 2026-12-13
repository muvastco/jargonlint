use crate::model::{Format, Input};
use crate::shared::Str;

#[derive(Debug)]
pub struct CommitRequest {
    pub format: Option<Format>,
    pub input: Input,
    pub range: Option<Str>,
}
