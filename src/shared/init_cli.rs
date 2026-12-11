use std::path::PathBuf;

use clap::Parser;

use crate::model::InitRequest;

#[derive(Debug, Parser)]
#[command(
    name = "init",
    about = "Write a new config with the base words as its words list"
)]
pub(crate) struct InitCli {
    #[arg(
        short,
        long,
        value_name = "PATH",
        help = "Write this config file instead of jargonlint.toml"
    )]
    config: Option<PathBuf>,
}

impl InitCli {
    pub(crate) fn into_init_request(self) -> InitRequest {
        InitRequest {
            config: self.config,
        }
    }
}
