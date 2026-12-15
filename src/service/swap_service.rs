use crate::domain::{ReadingLevel, SwapLookup, SwapReport, Tally};
use crate::model::{
    AppError, Config, Format, Input, LintResponse, PruneFilter, Source, SwapRequest,
};
use crate::repo::{ConsoleRepo, WordTreeRepo};
use crate::service::ParseService;
use crate::service::lint_service::build;
use crate::service::prune_service::{count, count_paths, only_in, serve, sources};
use crate::shared::{Memo, NonZeroUsize};

#[derive(Debug)]
pub struct SwapService;

impl SwapService {
    pub(crate) fn swap(request: SwapRequest) -> LintResponse {
        let SwapRequest {
            input,
            filter,
            format,
        } = request;
        serve(input, |input, user, config| {
            run(input, &filter, format, &user, config)
        })
    }
}

fn run(
    input: Input,
    filter: &PruneFilter,
    format: Option<Format>,
    user: &Source,
    config: Config,
) -> AppError<()> {
    let format = match format {
        Some(format) => format,
        None => config.output.format,
    };
    let mut named = Vec::with_capacity(usize::MIN);
    let sources = sources(input, &config, user, Some(&mut named))?;
    let only_in = only_in(filter, &config)?;
    let lint = build(config)?;
    let (mut tally, mut outside) = (Tally::new(&lint.words), Tally::new(&lint.words));
    count_paths(
        &named,
        only_in.as_ref(),
        filter.only_text,
        (&mut tally, &mut outside),
    );
    let (mut texts, mut upper) = (Tally::new(&lint.words), Tally::new(&lint.words));
    let lexers = Memo::default();
    for source in &sources {
        let found = ParseService::spans(&lexers, &source.path, &source.text, &lint.config.syntax)?;
        count(
            &lint,
            source,
            &found,
            only_in.as_ref(),
            filter.only_text,
            (&mut tally, &mut outside),
        );
        lint.texts(&source.path, &source.text, &found, (&mut texts, &mut upper));
    }
    let prune = &lint.config.prune;
    let picked = tally.matching(filter, (&outside, &texts), prune, |word| {
        ReadingLevel::syllables(word, lint.dictionary, &lint.config.syllables)
    });
    let mut rare: Vec<&str> = picked.0.iter().copied().collect();
    rare.sort_by_key(|&word| (tally.0.get(word).copied(), word));
    let tree = WordTreeRepo::tree();
    let mut merges = tally.merges(tree, prune);
    merges.retain(|merge| {
        merge
            .uses
            .iter()
            .skip(NonZeroUsize::MIN.get())
            .all(|&(word, _)| picked.contains(word))
    });
    let lookup = SwapLookup {
        prune,
        tally: &tally,
        texts: &texts,
        tree,
        upper: &upper,
    };
    let swaps = lookup.list(&rare, merges);
    ConsoleRepo::print(
        &lint.config.files,
        &SwapReport {
            format,
            list: &swaps,
        },
    )
}
