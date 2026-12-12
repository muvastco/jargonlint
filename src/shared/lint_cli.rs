use std::path::PathBuf;

use clap::error::ErrorKind;
use clap::parser::ValueSource;
use clap::{CommandFactory as _, FromArgMatches as _, Parser};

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
    after_help = "Exit code 0 means clean, 1 means hits, and 2 means a config, read or write error."
)]
pub struct LintCli {
    #[command(subcommand)]
    command: Option<CommandCli>,
    #[arg(
        short,
        long,
        value_name = "PATH",
        global = true,
        help = "Use this config file; init writes the file"
    )]
    config: Option<PathBuf>,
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
        let mut input = self.input.into_input();
        input.config.clone_from(&self.config);
        LintRequest {
            command: self
                .command
                .map(|command| command.into_command(self.config)),
            format: self.format,
            input,
            list_files: self.list_files,
            output_file: self.output_file,
            overrides: self.overrides.into_overrides(),
        }
    }

    pub fn request() -> LintRequest {
        let matches = Self::command().get_matches();
        let mut cli = Self::command();
        if let Some((name, _sub)) = matches.subcommand() {
            let local = matches
                .ids()
                .filter(|id| matches.value_source(id.as_str()) == Some(ValueSource::CommandLine))
                .any(|id| {
                    cli.get_arguments()
                        .any(|arg| arg.get_id() == id && !arg.is_global_set())
                });
            if local {
                cli.error(
                    ErrorKind::InvalidSubcommand,
                    format_args!("put {name} first, as only -c may come before the subcommand"),
                )
                .exit();
            }
        }
        match Self::from_arg_matches(&matches) {
            Ok(parsed) => parsed.into_lint_request(),
            Err(error) => error.exit(),
        }
    }
}
