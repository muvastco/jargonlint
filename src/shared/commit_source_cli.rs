use std::path::PathBuf;

use clap::Args;

use crate::shared::Str;

#[derive(Debug, Args)]
#[group(required = true, multiple = false)]
pub(crate) struct CommitSourceCli {
    #[arg(
        long,
        value_name = "PATH",
        help = "Lint the commit text in this file, as a commit-msg hook does"
    )]
    file: Option<PathBuf>,
    #[arg(long, help = "Lint one commit text from stdin")]
    stdin: bool,
    #[arg(
        value_name = "RANGE",
        help = "Lint each commit in this git range, like main..HEAD; merges are left out"
    )]
    range: Option<Str>,
}

impl CommitSourceCli {
    pub(crate) fn into_parts(self) -> (Vec<PathBuf>, bool, Option<Str>) {
        (self.file.into_iter().collect(), self.stdin, self.range)
    }
}
