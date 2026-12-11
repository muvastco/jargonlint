use clap::Parser;

use crate::model::{FORMATS, Format, PruneRequest};
use crate::shared::FormatName;
use crate::shared::choice_cli::ChoiceCli;
use crate::shared::input_cli::InputCli;
use crate::shared::prune_filter_cli::PruneFilterCli;

#[derive(Debug, Parser)]
#[command(
    name = "prune",
    about = "Count each allowed word, list them fewest first, and drop the rare ones from the config"
)]
pub(crate) struct PruneCli {
    #[command(flatten)]
    input: InputCli,
    #[arg(long, help = "Count and list, but keep the config as it is")]
    dry_run: bool,
    #[command(flatten)]
    filter: PruneFilterCli,
    #[arg(short, long, value_parser = ChoiceCli(FORMATS, FormatName), help = "Output format for --uses")]
    format: Option<Format>,
    #[arg(long, help = "List each use of each word to drop")]
    uses: bool,
}

impl PruneCli {
    pub(crate) fn into_prune_request(self) -> PruneRequest {
        PruneRequest {
            input: self.input.into_input(),
            dry_run: self.dry_run,
            filter: self.filter.into_prune_filter(),
            format: self.format,
            uses: self.uses,
        }
    }
}
