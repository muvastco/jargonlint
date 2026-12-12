use crate::domain::{Casing, FileHitSet, Lint, ReadingLevel, Report, Tally};
use crate::model::{
    AppError, Builtin, Config, Format, Input, LintResponse, PruneFilter, PruneRequest, RunError,
    Source, Span,
};
use crate::repo::{ConsoleRepo, FileRepo, SettingsRepo};
use crate::service::ParseService;
use crate::service::lint_service::{build, find_config, walk};
use crate::shared::{ConfigCheck, Deserialization, FilePath, Memo, PickTree, Serialization};

#[derive(Debug)]
pub struct PruneService;

impl PruneService {
    pub(crate) fn prune(request: PruneRequest) -> LintResponse {
        let PruneRequest {
            input,
            dry_run,
            filter,
            format,
            uses,
        } = request;
        serve(input, |input, user, config| {
            run(input, dry_run, &filter, format, uses, user, config)
        })
    }
}

pub(crate) fn config(input: &mut Input, builtin: &Builtin) -> AppError<(Config, Source)> {
    find_config(input, &builtin.files, false)?;
    let path = input
        .config
        .take()
        .map_or_else(|| FilePath::from(builtin.files.config.as_ref()), FilePath);
    let (mut config, user) = Deserialization::layered(
        SettingsRepo::defaults(),
        &builtin.files,
        FileRepo::read(path)?,
    )?;
    ConfigCheck::run(&config)?;
    Casing::check_names(&config.rules.path, &config.path)?;
    config.skip.paths.append(&mut input.ignore_patterns);
    Ok((config, user))
}

pub(crate) fn count(
    lint: &Lint,
    source: &Source,
    found: &[Span],
    only_in: Option<&PickTree>,
    only_text: bool,
    (tally, outside): (&mut Tally<'_>, &mut Tally<'_>),
) {
    lint.tally(&source.text, tally);
    let other_file = only_in.is_some_and(|globs| !globs.matches(&source.path));
    match (other_file, only_text) {
        (true, _) => lint.tally(&source.text, outside),
        (false, true) => lint.names(&source.path, &source.text, found, outside),
        (false, false) => {}
    }
}

pub(crate) fn only_in(filter: &PruneFilter, config: &Config) -> AppError<Option<PickTree>> {
    if filter.only_in.is_empty() {
        Ok(None)
    } else {
        Ok(Some(PickTree::new(
            &config.rules.files,
            &filter.only_in,
            &[],
        )?))
    }
}

fn run(
    input: Input,
    dry_run: bool,
    filter: &PruneFilter,
    format: Option<Format>,
    list_uses: bool,
    user: Source,
    config: Config,
) -> AppError<()> {
    let format = match format {
        Some(format) => format,
        None => config.output.format,
    };
    let sources = sources(input, &config, &user)?;
    let only_in = only_in(filter, &config)?;
    let lint = build(config)?;
    let mut tally = Tally::new(&lint.words);
    let mut outside = Tally::new(&lint.words);
    let (mut texts, mut upper) = (Tally::new(&lint.words), Tally::new(&lint.words));
    let lexers = Memo::default();
    let mut spans = Vec::with_capacity(usize::MIN);
    for source in &sources {
        let found = if filter.only_text || list_uses {
            ParseService::spans(&lexers, &source.path, &source.text, &lint.rules.syntax)?
        } else {
            Vec::with_capacity(usize::MIN)
        };
        count(
            &lint,
            source,
            &found,
            only_in.as_ref(),
            filter.only_text,
            (&mut tally, &mut outside),
        );
        if filter.only_text {
            lint.texts(&source.path, &source.text, &found, (&mut texts, &mut upper));
        }
        if list_uses {
            spans.push(found);
        }
    }
    let drop = tally.matching(filter, (&outside, &texts), &lint.rules.prune, |word| {
        ReadingLevel::syllables(word, lint.dictionary, &lint.rules.syllables)
    });
    let dropped = Tally(
        tally
            .0
            .iter()
            .filter(|(word, _count)| drop.contains(*word))
            .map(|(&word, &count)| (word, count))
            .collect(),
    );
    ConsoleRepo::print(&lint.rules.files, &dropped)?;
    if list_uses {
        let files: Vec<FileHitSet<'_>> = sources
            .into_iter()
            .zip(&spans)
            .map(|(source, found)| lint.uses(source.path, &source.text, found, &drop))
            .filter(|file| !file.hits.is_empty())
            .collect();
        ConsoleRepo::print(
            &lint.rules.files,
            &Report {
                files: &files,
                format,
            },
        )?;
    }
    let (pruned, removed) = Serialization::prune(user, &lint.rules, &drop)?;
    if dry_run {
        ConsoleRepo::to_prune(removed, &pruned.path);
        return Ok(());
    }
    ConsoleRepo::pruned(removed, &pruned.path);
    FileRepo::save(pruned)
}

pub(crate) fn serve<Run>(mut input: Input, run: Run) -> LintResponse
where
    Run: FnOnce(Input, Source, Config) -> AppError<()>,
{
    let builtin = match SettingsRepo::builtin() {
        Ok(builtin) => builtin,
        Err(error) => {
            ConsoleRepo::failed(error);
            return LintResponse::Broken;
        }
    };
    let (config, user) = match config(&mut input, &builtin) {
        Ok(pair) => pair,
        Err(error) => {
            ConsoleRepo::failed(error);
            return LintResponse::Failed(builtin.exit_failed);
        }
    };
    let failed = config.rules.exit_failed;
    match run(input, user, config) {
        Ok(()) => LintResponse::Clean,
        Err(error) => {
            ConsoleRepo::failed(error);
            LintResponse::Failed(failed)
        }
    }
}

pub(crate) fn sources(input: Input, config: &Config, user: &Source) -> AppError<Vec<Source>> {
    let file_rules = &config.rules.files;
    let mut sources = Vec::with_capacity(usize::MIN);
    if input.stdin {
        sources.push(ConsoleRepo::read_stdin(
            input
                .stdin_filename
                .map_or_else(|| FilePath::from(file_rules.stdin.as_ref()), FilePath),
            file_rules.byte_order_mark,
            config.skip.larger_than_bytes,
        )?);
    } else {
        for path in walk(input, config)? {
            if path.0.file_name() != user.path.0.file_name() || !FileRepo::same(&path, &user.path) {
                match FileRepo::read_text(path, file_rules.byte_order_mark, file_rules.binary_bytes)
                {
                    Ok(source) => sources.extend(source),
                    Err(RunError::Encoding { path }) => ConsoleRepo::skipped(&path),
                    Err(error) => return Err(error),
                }
            }
        }
    }
    Ok(sources)
}
