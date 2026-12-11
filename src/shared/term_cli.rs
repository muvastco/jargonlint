use clap::Parser;

use crate::model::{FORMATS, Format, TermRequest};
use crate::shared::FormatName;
use crate::shared::choice_cli::ChoiceCli;
use crate::shared::input_cli::InputCli;

#[derive(Debug, Parser)]
#[command(
    name = "terms",
    about = "List two words used for one thing, and words kept for one thing all through"
)]
pub(crate) struct TermCli {
    #[command(flatten)]
    input: InputCli,
    #[arg(
        short,
        long,
        value_parser = ChoiceCli(FORMATS, FormatName),
        help = "Output format: unix for one record per line"
    )]
    format: Option<Format>,
}

impl TermCli {
    pub(crate) fn into_term_request(self) -> TermRequest {
        TermRequest {
            input: self.input.into_input(),
            format: self.format,
        }
    }
}
