use clap::Parser;

use crate::model::{FORMATS, Format, StripRequest};
use crate::shared::FormatName;
use crate::shared::choice_cli::ChoiceCli;
use crate::shared::input_cli::InputCli;

#[derive(Debug, Parser)]
#[command(
    name = "strip",
    about = "Strip the comments that comments.strip targets from each file"
)]
pub(crate) struct StripCli {
    #[command(flatten)]
    input: InputCli,
    #[arg(
        long,
        help = "List the comments to strip, but leave the files as they are"
    )]
    dry_run: bool,
    #[arg(short, long, value_parser = ChoiceCli(FORMATS, FormatName), help = "Output format for --dry-run")]
    format: Option<Format>,
}

impl StripCli {
    pub(crate) fn into_strip_request(self) -> StripRequest {
        StripRequest {
            input: self.input.into_input(),
            dry_run: self.dry_run,
            format: self.format,
        }
    }
}
