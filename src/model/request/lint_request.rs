use crate::model::{Command, Format, Input, OverrideSet};
use crate::shared::PathBuf;

#[derive(Debug)]
pub struct LintRequest {
    pub command: Option<Command>,
    pub format: Option<Format>,
    pub input: Input,
    pub list_files: bool,
    pub output_file: Option<PathBuf>,
    pub overrides: OverrideSet,
}
