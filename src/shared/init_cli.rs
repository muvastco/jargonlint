use clap::Parser;

use crate::model::InitRequest;

#[derive(Debug, Parser)]
#[command(
    name = "init",
    about = "Write a new config with the base words as its words list"
)]
pub(crate) struct InitCli;

impl InitCli {
    pub(crate) const fn init_request() -> InitRequest {
        InitRequest { config: None }
    }
}
