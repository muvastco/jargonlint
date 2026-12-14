use clap::Parser;

#[derive(Debug, Parser)]
#[command(name = "where", about = "Print the path of this binary")]
pub(crate) struct WhereCli;
