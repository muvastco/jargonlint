use crate::model::{Command, Format, PathBuf};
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
