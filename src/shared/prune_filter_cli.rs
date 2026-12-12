use clap::Args;

use crate::model::PruneFilter;
use crate::shared::Str;

#[derive(Debug, Args)]
pub(crate) struct PruneFilterCli {
    #[arg(
        long,
        value_name = "COUNT",
        help = "Pick words used this many times or fewer (0 if no other filter)"
    )]
    max_count: Option<usize>,
    #[arg(
        long,
        help = "Pick only words with a base form on the list, as in exits for exit"
    )]
    has_base: bool,
    #[arg(
        long,
        value_name = "LENGTH",
        help = "Pick words with more chars than this"
    )]
    longer_than: Option<usize>,
    #[arg(
        long,
        value_name = "COUNT",
        help = "Pick words with more syllables than this"
    )]
    more_syllables_than: Option<usize>,
    #[arg(
        long = "only-in",
        value_name = "GLOB",
        help = "Pick only words used in files matching this glob and no other files; may repeat"
    )]
    only_in: Vec<Str>,
    #[arg(
        long,
        help = "Pick only words used as text (markdown, string or comment), not as a name in code"
    )]
    only_text: bool,
    #[arg(
        long = "word",
        value_name = "WORD",
        help = "Pick only this word; may repeat"
    )]
    words: Vec<Str>,
}

impl PruneFilterCli {
    pub(crate) fn into_prune_filter(self) -> PruneFilter {
        PruneFilter {
            max_count: self.max_count,
            has_base: self.has_base,
            longer_than: self.longer_than,
            more_syllables_than: self.more_syllables_than,
            only_in: self.only_in,
            only_text: self.only_text,
            words: self.words,
        }
    }
}
