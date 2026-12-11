use crate::model::{
    AppError, Config, FilePath, Format, Input, Set, Source, TermRequest, TermTally,
};
use crate::repo::{ConsoleRepo, PosRepo, WordTreeRepo};
use crate::service::ParseService;
use crate::service::lint_service::build;
use crate::service::prune_service::{serve, sources};
use crate::shared::{LintResponse, Memo, Parallelism, TermReport};

#[derive(Debug)]
pub struct TermService;

impl TermService {
    pub(crate) fn terms(request: TermRequest) -> LintResponse {
        let TermRequest { input, format } = request;
        serve(input, |input, user, config| {
            run(input, format, &user, config)
        })
    }
}

fn run(input: Input, format: Option<Format>, user: &Source, config: Config) -> AppError<()> {
    let format = match format {
        Some(format) => format,
        None => config.output.format,
    };
    let sources = sources(input, &config, user)?;
    let threads = config.threads;
    let lint = build(config)?;
    let tree = WordTreeRepo::tree();
    let lexers = Memo::default();
    let mut tally = TermTally::default();
    for found in Parallelism::map(
        threads,
        sources.iter().enumerate().collect(),
        |(file, source)| {
            let spans =
                ParseService::spans(&lexers, &source.path, &source.text, &lint.rules.syntax)?;
            let mut found = TermTally::default();
            lint.term_tally((file, &source.path), &source.text, &spans, tree, &mut found);
            Ok(found)
        },
    ) {
        let found: TermTally = found?;
        tally.breaks.extend(found.breaks);
        tally.docs.extend(found.docs);
        tally.fits.extend(found.fits);
    }
    let empty = Set::default();
    let terms = lint.terms.as_ref().map_or(&empty, |terms| &terms.words);
    let found = lint
        .lookup(tree)
        .list(tally, terms, PosRepo::parts_of_speech());
    ConsoleRepo::terms(
        FilePath::from(lint.rules.files.stdout.as_ref()),
        &TermReport {
            format,
            list: &found,
            sources: &sources,
        },
    )
}
