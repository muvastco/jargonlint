use clap::Subcommand;

use crate::model::Command;
use crate::shared::init_cli::InitCli;
use crate::shared::prune_cli::PruneCli;
use crate::shared::strip_cli::StripCli;
use crate::shared::swap_cli::SwapCli;
use crate::shared::term_cli::TermCli;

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
    #[command(
        about = "List words on the list that mean the same, and common words to use in place of rare ones"
    )]
    Swap(SwapCli),
    #[command(
        about = "List two words used for one thing, and words kept for one thing all through"
    )]
    Terms(TermCli),
}

impl CommandCli {
    pub(crate) fn into_command(self) -> Command {
        match self {
            Self::Init(init) => Command::Init(init.into_init_request()),
            Self::Prune(prune) => Command::Prune(prune.into_prune_request()),
            Self::Strip(strip) => Command::Strip(strip.into_strip_request()),
            Self::Swap(swap) => Command::Swap(swap.into_swap_request()),
            Self::Terms(terms) => Command::Terms(terms.into_term_request()),
        }
    }
}
