use std::path::PathBuf;

use clap::Args;

use crate::model::{Input, Str};

#[derive(Debug, Args)]
pub(crate) struct InputCli {
    #[arg(short, long, value_name = "PATH", help = "Use this config file")]
    config: Option<PathBuf>,
    #[arg(
        long = "ignore-pattern",
        value_name = "GLOB",
        help = "Skip paths matching this glob, on top of skip.paths"
    )]
    ignore_patterns: Vec<Str>,
    #[arg(
        conflicts_with = "stdin",
        help = "Files and folders to lint; a named file is always read, a named folder keeps to the check globs, and - reads stdin"
    )]
    paths: Vec<PathBuf>,
    #[arg(long, help = "Lint text read from stdin")]
    stdin: bool,
    #[arg(
        long,
        value_name = "PATH",
        requires = "stdin",
        help = "Path to report for stdin text; the check globs match it"
    )]
    stdin_filename: Option<PathBuf>,
}

impl InputCli {
    pub(crate) fn into_input(self) -> Input {
        Input {
            config: self.config,
            ignore_patterns: self.ignore_patterns,
            paths: self.paths,
            stdin: self.stdin,
            stdin_filename: self.stdin_filename,
        }
    }
}
