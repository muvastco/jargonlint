use std::path::PathBuf;

use clap::error::ErrorKind;
use clap::{ArgMatches, CommandFactory as _, Error, FromArgMatches, Subcommand};

use crate::model::Command;
use crate::shared::branch_cli::BranchCli;
use crate::shared::commit_cli::CommitCli;
use crate::shared::init_cli::InitCli;
use crate::shared::prune_cli::PruneCli;
use crate::shared::strip_cli::StripCli;
use crate::shared::swap_cli::SwapCli;
use crate::shared::term_cli::TermCli;
use crate::shared::where_cli::WhereCli;

#[derive(Debug)]
pub(crate) struct CommandCli(Command);

impl CommandCli {
    fn commands() -> Vec<clap::Command> {
        vec![
            BranchCli::command(),
            CommitCli::command(),
            InitCli::command(),
            PruneCli::command(),
            StripCli::command(),
            SwapCli::command(),
            TermCli::command(),
            WhereCli::command(),
        ]
    }

    pub(crate) fn into_command(self, config: Option<PathBuf>) -> Command {
        let mut command = self.0;
        match &mut command {
            Command::Branch(branch) => branch.input.config = config,
            Command::Commit(commit) => commit.input.config = config,
            Command::Init(init) => init.config = config,
            Command::Prune(prune) => prune.input.config = config,
            Command::Strip(strip) => strip.input.config = config,
            Command::Swap(swap) => swap.input.config = config,
            Command::Terms(terms) => terms.input.config = config,
            Command::Where => {}
        }
        command
    }
}

impl FromArgMatches for CommandCli {
    fn from_arg_matches(matches: &ArgMatches) -> Result<Self, Error> {
        let Some((name, sub)) = matches.subcommand() else {
            return Err(Error::new(ErrorKind::MissingSubcommand));
        };
        let named = |cli: clap::Command| cli.get_name() == name;
        let command = if named(BranchCli::command()) {
            Command::Branch(BranchCli::from_arg_matches(sub)?.into_branch_request())
        } else if named(CommitCli::command()) {
            Command::Commit(CommitCli::from_arg_matches(sub)?.into_commit_request())
        } else if named(InitCli::command()) {
            let InitCli = InitCli::from_arg_matches(sub)?;
            Command::Init(InitCli::init_request())
        } else if named(PruneCli::command()) {
            Command::Prune(PruneCli::from_arg_matches(sub)?.into_prune_request())
        } else if named(StripCli::command()) {
            Command::Strip(StripCli::from_arg_matches(sub)?.into_strip_request())
        } else if named(SwapCli::command()) {
            Command::Swap(SwapCli::from_arg_matches(sub)?.into_swap_request())
        } else if named(TermCli::command()) {
            Command::Terms(TermCli::from_arg_matches(sub)?.into_term_request())
        } else if named(WhereCli::command()) {
            let WhereCli = WhereCli::from_arg_matches(sub)?;
            Command::Where
        } else {
            return Err(Error::new(ErrorKind::InvalidSubcommand));
        };
        Ok(Self(command))
    }

    fn update_from_arg_matches(&mut self, matches: &ArgMatches) -> Result<(), Error> {
        *self = Self::from_arg_matches(matches)?;
        Ok(())
    }
}

impl Subcommand for CommandCli {
    fn augment_subcommands(cmd: clap::Command) -> clap::Command {
        cmd.subcommands(Self::commands())
    }

    fn augment_subcommands_for_update(cmd: clap::Command) -> clap::Command {
        Self::augment_subcommands(cmd)
    }

    fn has_subcommand(name: &str) -> bool {
        Self::commands().iter().any(|cli| cli.get_name() == name)
    }
}
