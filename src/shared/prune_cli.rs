use clap::Args;

use crate::model::PruneRequest;
use crate::shared::format_cli::FormatCli;
use crate::shared::input_cli::InputCli;
use crate::shared::prune_filter_cli::PruneFilterCli;

#[derive(Debug, Args)]
pub(crate) struct PruneCli {
    #[command(flatten)]
    input: InputCli,
    #[arg(long, help = "Count and list, but keep the config as it is")]
    dry_run: bool,
    #[command(flatten)]
    filter: PruneFilterCli,
    #[arg(short, long, value_enum, help = "Output format for --uses")]
    format: Option<FormatCli>,
    #[arg(long, help = "List each use of each word to drop")]
    uses: bool,
}

impl PruneCli {
    pub(crate) fn into_prune_request(self) -> PruneRequest {
        PruneRequest {
            input: self.input.into_input(),
            dry_run: self.dry_run,
            filter: self.filter.into_prune_filter(),
            format: self.format.map(FormatCli::into_format),
            uses: self.uses,
        }
    }
}
