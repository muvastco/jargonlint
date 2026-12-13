use clap::Parser;

use crate::model::{BranchRequest, FORMATS, Format, Input};
use crate::shared::choice_cli::ChoiceCli;
use crate::shared::{FormatName, Str};

#[derive(Debug, Parser)]
#[command(
    name = "branch",
    about = "Lint a branch name: the words, the case, and the prefix"
)]
pub(crate) struct BranchCli {
    #[arg(
        value_name = "NAME",
        help = "Branch name to lint; with no name, the branch you are on"
    )]
    name: Option<Str>,
    #[arg(
        short,
        long,
        value_parser = ChoiceCli(FORMATS, FormatName),
        help = "Output format: unix for one record per line"
    )]
    format: Option<Format>,
}

impl BranchCli {
    pub(crate) fn into_branch_request(self) -> BranchRequest {
        BranchRequest {
            format: self.format,
            input: Input {
                config: None,
                ignore_patterns: Vec::with_capacity(usize::MIN),
                paths: Vec::with_capacity(usize::MIN),
                stdin: false,
                stdin_filename: None,
            },
            name: self.name,
        }
    }
}
