use clap::Args;

use crate::model::TermRequest;
use crate::shared::format_cli::FormatCli;
use crate::shared::input_cli::InputCli;

#[derive(Debug, Args)]
pub(crate) struct TermCli {
    #[command(flatten)]
    input: InputCli,
    #[arg(
        short,
        long,
        value_enum,
        help = "Output format: unix for one record per line"
    )]
    format: Option<FormatCli>,
}

impl TermCli {
    pub(crate) fn into_term_request(self) -> TermRequest {
        TermRequest {
            input: self.input.into_input(),
            format: self.format.map(FormatCli::into_format),
        }
    }
}
