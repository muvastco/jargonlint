use std::path::PathBuf;

use clap::Parser;

use crate::model::{FORMATS, Format, LintRequest};
use crate::shared::FormatName;
use crate::shared::choice_cli::ChoiceCli;
use crate::shared::command_cli::CommandCli;
use crate::shared::input_cli::InputCli;
use crate::shared::overrides_cli::OverridesCli;

#[derive(Debug, Parser)]
#[command(
    version,
    long_version = include_str!(concat!(env!("OUT_DIR"), "/version.txt")),
    about,
    args_conflicts_with_subcommands = true,
    after_help = "Exit code 0 means clean, 1 means hits, and 2 means a config, read or write error."
)]
pub struct LintCli {
    #[command(subcommand)]
    command: Option<CommandCli>,
    #[arg(short, long, value_parser = ChoiceCli(FORMATS, FormatName), help = "Output format")]
    format: Option<Format>,
    #[command(flatten)]
    input: InputCli,
    #[arg(
        long,
        conflicts_with = "stdin",
        conflicts_with = "output_file",
        help = "List the files read for text or names, one per line, and lint none"
    )]
    list_files: bool,
    #[arg(
        short,
        long,
        value_name = "PATH",
        help = "Write the report to this file instead of stdout"
    )]
    output_file: Option<PathBuf>,
    #[command(flatten)]
    overrides: OverridesCli,
}

impl LintCli {
    fn into_lint_request(self) -> LintRequest {
        LintRequest {
            command: self.command.map(CommandCli::into_command),
            format: self.format,
            input: self.input.into_input(),
            list_files: self.list_files,
            output_file: self.output_file,
            overrides: self.overrides.into_overrides(),
        }
    }

    pub fn request() -> LintRequest {
        Self::parse().into_lint_request()
    }
}
