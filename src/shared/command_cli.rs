use clap::Subcommand;

use crate::model::Command;
use crate::shared::init_cli::InitCli;
use crate::shared::prune_cli::PruneCli;
use crate::shared::strip_cli::StripCli;

#[derive(Debug, Subcommand)]
pub(crate) enum CommandCli {
    #[command(about = "Write a new config with the base words as its words list")]
    Init(InitCli),
    #[command(
        about = "Count each allowed word, list them fewest first, and drop the rare ones from the config"
    )]
    Prune(PruneCli),
    #[command(about = "Strip the comments that comments.strip targets from each file")]
    Strip(StripCli),
}

impl CommandCli {
    pub(crate) fn into_command(self) -> Command {
        match self {
            Self::Init(init) => Command::Init(init.into_init_request()),
            Self::Prune(prune) => Command::Prune(prune.into_prune_request()),
            Self::Strip(strip) => Command::Strip(strip.into_strip_request()),
        }
    }
}
