use crate::models::{Format, Input};

#[derive(Debug)]
pub struct StripRequest {
    pub input: Input,
    pub dry_run: bool,
    pub format: Option<Format>,
}
