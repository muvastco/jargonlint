use crate::domain::ReadingLevel;
use crate::model::{
    AppError, Builtin, Config, FileHitSet, FilePath, Format, Input, PruneFilter, PruneRequest,
    Source, Tally, Traversal,
};
use crate::repo::{ConsoleRepo, FileRepo, SettingsRepo};
use crate::service::ParseService;
use crate::service::lint_service::{build, walk};
use crate::shared::{Deserialization, LintResponse, Log, Memo, Report, Serialization};

#[derive(Debug)]
pub struct PruneService;

impl PruneService {
    pub(crate) fn prune(request: PruneRequest) -> LintResponse {
        let builtin = match SettingsRepo::builtin() {
            Ok(builtin) => builtin,
            Err(error) => {
                Log::failed(&error);
                return LintResponse::Broken;
            }
        };
        let PruneRequest {
            mut input,
            dry_run,
            filter,
            format,
            uses,
        } = request;
        let (config, user) = match config(&mut input, &builtin) {
            Ok(pair) => pair,
            Err(error) => {
                Log::failed(&error);
                return LintResponse::Failed(builtin.exit_failed);
            }
        };
        let failed = config.rules.exit_failed;
        match run(input, dry_run, &filter, format, uses, user, config) {
            Ok(()) => LintResponse::Clean,
            Err(error) => {
                Log::failed(&error);
                LintResponse::Failed(failed)
            }
        }
    }
}

fn config(input: &mut Input, builtin: &Builtin) -> AppError<(Config, Source)> {
    let path = input
        .config
        .take()
        .map_or_else(|| FilePath::from(builtin.files.config.as_ref()), FilePath);
    let (mut config, user) =
        Deserialization::layered(SettingsRepo::defaults(), FileRepo::read(path)?)?;
    config.skip.paths.append(&mut input.ignore_patterns);
    Ok((config, user))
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
    let file_rules = &config.rules.files;
    let mut sources = Vec::with_capacity(usize::MIN);
    if input.stdin {
        sources.push(ConsoleRepo::read_stdin(
            input
                .stdin_filename
                .map_or_else(|| FilePath::from(file_rules.stdin.as_ref()), FilePath),
            file_rules.byte_order_mark,
        )?);
    } else {
        for path in walk(input, &config)? {
            if !path.same(&user.path) {
                sources.push(FileRepo::read_text(path, file_rules.byte_order_mark)?);
            }
        }
    }
    let only_in = if filter.only_in.is_empty() {
        None
    } else {
        Some(Traversal::new(&config.rules.files, &filter.only_in, &[])?)
    };
    let lint = build(config)?;
    let mut tally = Tally::new(&lint.words);
    let mut outside = Tally::new(&lint.words);
    let lexers = Memo::default();
    let mut spans = Vec::with_capacity(usize::MIN);
    for source in &sources {
        let found = if filter.only_text || list_uses {
            ParseService::spans(&lexers, &source.path, &source.text, &lint.rules.syntax)?
        } else {
            Vec::with_capacity(usize::MIN)
        };
        lint.tally(&source.text, &mut tally);
        let other_file = only_in
            .as_ref()
            .is_some_and(|globs| !globs.matches(&source.path));
        match (other_file, filter.only_text) {
            (true, _) => lint.tally(&source.text, &mut outside),
            (false, true) => lint.names(&source.path, &source.text, &found, &mut outside),
            (false, false) => {}
        }
        if list_uses {
            spans.push(found);
        }
    }
    ConsoleRepo::tally(FilePath::from(lint.rules.files.stdout.as_ref()), &tally)?;
    let drop = tally.matching(filter, &outside, &lint.rules.prune, |word| {
        ReadingLevel::syllables(word, lint.dictionary, &lint.rules.syllables)
    });
    if list_uses {
        let files: Vec<FileHitSet<'_>> = sources
            .into_iter()
            .zip(&spans)
            .map(|(source, found)| lint.uses(source.path, &source.text, found, &drop))
            .filter(|file| !file.hits.is_empty())
            .collect();
        let stdout = FilePath::from(lint.rules.files.stdout.as_ref());
        ConsoleRepo::stdout(
            stdout,
            &Report {
                files: &files,
                format,
            },
        )?;
    }
    let (pruned, removed) = Serialization::prune(user, &lint.rules, &drop)?;
    if dry_run {
        Log::to_prune(removed, &pruned.path);
        return Ok(());
    }
    Log::pruned(removed, &pruned.path);
    FileRepo::save(pruned)
}
