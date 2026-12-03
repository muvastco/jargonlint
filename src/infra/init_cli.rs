use std::path::PathBuf;

use clap::Args;

use crate::models::InitRequest;

#[derive(Debug, Args)]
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
