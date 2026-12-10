use clap::Args;

use crate::model::SwapRequest;
use crate::shared::format_cli::FormatCli;
use crate::shared::input_cli::InputCli;
use crate::shared::prune_filter_cli::PruneFilterCli;

#[derive(Debug, Args)]
pub(crate) struct SwapCli {
    #[command(flatten)]
    input: InputCli,
    #[command(flatten)]
    filter: PruneFilterCli,
    #[arg(
        short,
        long,
        value_enum,
        help = "Output format: unix for one record per line"
    )]
    format: Option<FormatCli>,
}

impl SwapCli {
    pub(crate) fn into_swap_request(self) -> SwapRequest {
        SwapRequest {
            input: self.input.into_input(),
            filter: self.filter.into_prune_filter(),
            format: self.format.map(FormatCli::into_format),
        }
    }
}
