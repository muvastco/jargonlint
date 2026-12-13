use clap::Parser;

use crate::model::{CommitRequest, FORMATS, Format, Input};
use crate::shared::FormatName;
use crate::shared::choice_cli::ChoiceCli;
use crate::shared::commit_source_cli::CommitSourceCli;

#[derive(Debug, Parser)]
#[command(
    name = "commit",
    about = "Lint commit text: the words, the grade, and the subject form"
)]
pub(crate) struct CommitCli {
    #[command(flatten)]
    source: CommitSourceCli,
    #[arg(
        short,
        long,
        value_parser = ChoiceCli(FORMATS, FormatName),
        help = "Output format: unix for one record per line"
    )]
    format: Option<Format>,
}

impl CommitCli {
    pub(crate) fn into_commit_request(self) -> CommitRequest {
        let (paths, stdin, range) = self.source.into_parts();
        CommitRequest {
            format: self.format,
            input: Input {
                config: None,
                ignore_patterns: Vec::with_capacity(usize::MIN),
                paths,
                stdin,
                stdin_filename: None,
            },
            range,
        }
    }
}
