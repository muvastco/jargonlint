use crate::shared::{PathBuf, Str};

#[derive(Debug)]
pub struct Input {
    pub config: Option<PathBuf>,
    pub ignore_patterns: Vec<Str>,
    pub paths: Vec<PathBuf>,
    pub stdin: bool,
    pub stdin_filename: Option<PathBuf>,
}
