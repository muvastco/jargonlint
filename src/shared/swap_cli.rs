use clap::Parser;

use crate::model::{FORMATS, Format, SwapRequest};
use crate::shared::FormatName;
use crate::shared::choice_cli::ChoiceCli;
use crate::shared::input_cli::InputCli;
use crate::shared::prune_filter_cli::PruneFilterCli;

#[derive(Debug, Parser)]
#[command(
    name = "swap",
    about = "List words on the list that mean the same, and common words to use in place of rare ones"
)]
pub(crate) struct SwapCli {
    #[command(flatten)]
    input: InputCli,
    #[command(flatten)]
    filter: PruneFilterCli,
    #[arg(
        short,
        long,
        value_parser = ChoiceCli(FORMATS, FormatName),
        help = "Output format: unix for one record per line"
    )]
    format: Option<Format>,
}

impl SwapCli {
    pub(crate) fn into_swap_request(self) -> SwapRequest {
        SwapRequest {
            input: self.input.into_input(),
            filter: self.filter.into_prune_filter(),
            format: self.format,
        }
    }
}
