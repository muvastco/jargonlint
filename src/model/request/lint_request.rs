use std::path::PathBuf;

use crate::model::{Command, Format};
use crate::model::{Input, OverrideSet};

#[derive(Debug)]
pub struct LintRequest {
    pub command: Option<Command>,
    pub format: Option<Format>,
    pub input: Input,
    pub list_files: bool,
    pub output_file: Option<PathBuf>,
    pub overrides: OverrideSet,
}
