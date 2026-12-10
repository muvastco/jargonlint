use crate::domain::{ReadingLevel, SwapLookup};
use crate::model::{
    AppError, Config, FilePath, Format, Input, PruneFilter, Source, SwapRequest, Tally,
};
use crate::repo::{ConsoleRepo, WordTreeRepo};
use crate::service::ParseService;
use crate::service::lint_service::build;
use crate::service::prune_service::{count, only_in, serve, sources};
use crate::shared::{LintResponse, Memo, NonZeroUsize, SwapReport};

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
    let sources = sources(input, &config, user)?;
    let only_in = only_in(filter, &config)?;
    let lint = build(config)?;
    let (mut tally, mut outside) = (Tally::new(&lint.words), Tally::new(&lint.words));
    let (mut texts, mut upper) = (Tally::new(&lint.words), Tally::new(&lint.words));
    let lexers = Memo::default();
    for source in &sources {
        let found = ParseService::spans(&lexers, &source.path, &source.text, &lint.rules.syntax)?;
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
    let rules = &lint.rules.prune;
    let picked = tally.matching(filter, &outside, rules, |word| {
        ReadingLevel::syllables(word, lint.dictionary, &lint.rules.syllables)
    });
    let mut rare: Vec<&str> = picked.0.into_iter().collect();
    rare.sort_by_key(|&word| (tally.0.get(word).copied(), word));
    let tree = WordTreeRepo::tree();
    let mut merges = tally.merges(tree, rules);
    if let Some(max) = filter.max_count {
        merges.retain(|merge| {
            merge
                .uses
                .iter()
                .skip(NonZeroUsize::MIN.get())
                .all(|&(_, uses)| uses <= max)
        });
    }
    let lookup = SwapLookup {
        rules,
        tally: &tally,
        texts: &texts,
        tree,
        upper: &upper,
    };
    let swaps = lookup.list(&rare, merges);
    ConsoleRepo::swaps(
        FilePath::from(lint.rules.files.stdout.as_ref()),
        &SwapReport {
            format,
            list: &swaps,
        },
    )
}
