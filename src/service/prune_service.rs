use crate::domain::{Casing, FileHitSet, Lint, ReadingLevel, Report, Tally};
use crate::model::{
    AppError, Builtin, Config, Format, Hit, Input, LintResponse, Problem, PruneFilter,
    PruneRequest, RunError, Source, Span, UseKind, WordConfig,
};
use crate::repo::{ConsoleRepo, FileRepo, SettingsRepo};
use crate::service::ParseService;
use crate::service::lint_service::{build, content, find_config, merge, path_words, roots};
use crate::shared::{
    ConfigCheck, Deserialization, FilePath, Memo, PickTree, Serialization, Set, Str,
};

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
    Casing::check_names(&config.path)?;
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

pub(crate) fn count_paths(
    named: &[(FilePath, Vec<Str>)],
    only_in: Option<&PickTree>,
    only_text: bool,
    (tally, outside): (&mut Tally<'_>, &mut Tally<'_>),
) {
    for (path, words) in named {
        let other = only_text || only_in.is_some_and(|globs| !globs.matches(path));
        for word in words {
            tally.add(word);
            if other {
                outside.add(word);
            }
        }
    }
}

pub(crate) fn only_in(filter: &PruneFilter, config: &Config) -> AppError<Option<PickTree>> {
    if filter.only_in.is_empty() {
        Ok(None)
    } else {
        Ok(Some(PickTree::new(&config.files, &filter.only_in, &[])?))
    }
}

fn path_uses(
    named: Vec<(FilePath, Vec<Str>)>,
    drop: &Set<&str>,
    text: &WordConfig,
) -> Vec<FileHitSet<'static>> {
    named
        .into_iter()
        .filter_map(|(path, words)| {
            let hits: Vec<Hit<'static>> = words
                .into_iter()
                .filter(|word| drop.contains(word.as_ref()))
                .map(|word| Hit {
                    line: text.first_line,
                    col: text.first_col,
                    problem: Problem::Use {
                        word,
                        kind: UseKind::Path,
                    },
                })
                .collect();
            (!hits.is_empty()).then(|| FileHitSet::new(path, hits))
        })
        .collect()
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
    let mut named = Vec::with_capacity(usize::MIN);
    let sources = sources(input, &config, &user, Some(&mut named))?;
    let only_in = only_in(filter, &config)?;
    let lint = build(config)?;
    let mut tally = Tally::new(&lint.words);
    let mut outside = Tally::new(&lint.words);
    count_paths(
        &named,
        only_in.as_ref(),
        filter.only_text,
        (&mut tally, &mut outside),
    );
    let (mut texts, mut upper) = (Tally::new(&lint.words), Tally::new(&lint.words));
    let lexers = Memo::default();
    let mut spans = Vec::with_capacity(usize::MIN);
    for source in &sources {
        let found = if filter.only_text || list_uses {
            ParseService::spans(&lexers, &source.path, &source.text, &lint.config.syntax)?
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
    let drop = tally.matching(filter, (&outside, &texts), &lint.config.prune, |word| {
        ReadingLevel::syllables(word, lint.dictionary, &lint.config.syllables)
    });
    let dropped = Tally(
        tally
            .0
            .iter()
            .filter(|(word, _count)| drop.contains(*word))
            .map(|(&word, &count)| (word, count))
            .collect(),
    );
    ConsoleRepo::print(&lint.config.files, &dropped)?;
    if list_uses {
        let mut files: Vec<FileHitSet<'_>> = sources
            .into_iter()
            .zip(&spans)
            .map(|(source, found)| lint.uses(source.path, &source.text, found, &drop))
            .filter(|file| !file.hits.is_empty())
            .collect();
        merge(&mut files, path_uses(named, &drop, &lint.config.words));
        ConsoleRepo::print(
            &lint.config.files,
            &Report {
                files: &files,
                format,
            },
        )?;
    }
    let (pruned, removed) = Serialization::prune(user, &lint.config, &drop)?;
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
    let failed = config.output.exit_failed;
    match run(input, user, config) {
        Ok(()) => LintResponse::Clean,
        Err(error) => {
            ConsoleRepo::failed(error);
            LintResponse::Failed(failed)
        }
    }
}

pub(crate) fn sources(
    input: Input,
    config: &Config,
    user: &Source,
    named: Option<&mut Vec<(FilePath, Vec<Str>)>>,
) -> AppError<Vec<Source>> {
    let files = &config.files;
    let mut sources = Vec::with_capacity(usize::MIN);
    if input.stdin {
        sources.push(ConsoleRepo::read_stdin(
            input
                .stdin_filename
                .map_or_else(|| FilePath::from(files.stdin.as_ref()), FilePath),
            files.byte_order_mark,
            config.skip.larger_than_bytes,
        )?);
    } else {
        let roots = roots(input, files)?;
        if let Some(named) = named {
            *named = path_words(&roots, config)?;
        }
        for path in content(&roots, config)? {
            if path.0.file_name() != user.path.0.file_name() || !FileRepo::same(&path, &user.path) {
                match FileRepo::read_text(path, files.byte_order_mark, files.binary_bytes) {
                    Ok(source) => sources.extend(source),
                    Err(RunError::Encoding { path }) => ConsoleRepo::skipped(&path),
                    Err(error) => return Err(error),
                }
            }
        }
    }
    Ok(sources)
}
