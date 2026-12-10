use clap::Args;

use crate::model::StripRequest;
use crate::shared::format_cli::FormatCli;
use crate::shared::input_cli::InputCli;

#[derive(Debug, Args)]
pub(crate) struct StripCli {
    #[command(flatten)]
    input: InputCli,
    #[arg(
        long,
        help = "List the comments to strip, but leave the files as they are"
    )]
    dry_run: bool,
    #[arg(short, long, value_enum, help = "Output format for --dry-run")]
    format: Option<FormatCli>,
}

impl StripCli {
    pub(crate) fn into_strip_request(self) -> StripRequest {
        StripRequest {
            input: self.input.into_input(),
            dry_run: self.dry_run,
            format: self.format.map(FormatCli::into_format),
        }
    }
}
