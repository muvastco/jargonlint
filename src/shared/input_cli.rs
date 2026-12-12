use std::path::PathBuf;

use clap::Args;

use crate::model::Input;
use crate::shared::Str;

#[derive(Debug, Args)]
pub(crate) struct InputCli {
    #[arg(
        long = "ignore-pattern",
        value_name = "GLOB",
        help = "Skip paths matching this glob, on top of skip.paths"
    )]
    ignore_patterns: Vec<Str>,
    #[arg(
        conflicts_with = "stdin",
        help = "Files and folders to lint; a named file is always read, a named folder keeps to the check globs, and - means stdin"
    )]
    paths: Vec<PathBuf>,
    #[arg(long, help = "Lint text read from stdin")]
    stdin: bool,
    #[arg(
        long,
        value_name = "PATH",
        requires = "stdin",
        help = "Path to report for stdin text; the check globs match that path"
    )]
    stdin_filename: Option<PathBuf>,
}

impl InputCli {
    pub(crate) fn into_input(self) -> Input {
        Input {
            config: None,
            ignore_patterns: self.ignore_patterns,
            paths: self.paths,
            stdin: self.stdin,
            stdin_filename: self.stdin_filename,
        }
    }
}
