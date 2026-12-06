use crate::domain::{Lint, Strip};
use crate::infra::{LintResponse, Log, Memo, Report};
use crate::models::{
    AppError, Config, Cut, FileHits, FilePath, Format, Input, Overrides, Source, StripRequest,
};
use crate::repos::{ConsoleRepo, FileRepo, SettingsRepo};
use crate::services::LintService;
use crate::services::lint_service::{build, config, walk};

#[derive(Debug)]
pub struct StripService;

impl StripService {
    pub(crate) fn strip(request: StripRequest) -> LintResponse {
        let builtin = match SettingsRepo::builtin() {
            Ok(builtin) => builtin,
            Err(error) => {
                Log::failed(&error);
                return LintResponse::Broken;
            }
        };
        let StripRequest {
            mut input,
            dry_run,
            format,
        } = request;
        let config = match config(&mut input, Overrides::default(), &builtin) {
            Ok(config) => config,
            Err(error) => {
                Log::failed(&error);
                return LintResponse::Failed(builtin.exit_failed);
            }
        };
        let failed = config.rules.exit_failed;
        match run(input, dry_run, format, config) {
            Ok(response) => response,
            Err(error) => {
                Log::failed(&error);
                LintResponse::Failed(failed)
            }
        }
    }
}

fn report(
    lint: &Lint,
    found: Vec<(Source, Vec<Cut>)>,
    format: Format,
    stdout: FilePath,
) -> AppError<LintResponse> {
    let files: Vec<FileHits<'_>> = found
        .into_iter()
        .filter(|(_source, cuts)| !cuts.is_empty())
        .map(|(source, cuts)| {
            let mut hits = Vec::new();
            lint.comments(&source.text, &cuts, &mut hits);
            FileHits::new(source.path, hits)
        })
        .collect();
    ConsoleRepo::stdout(
        stdout,
        &Report {
            files: &files,
            format,
        },
    )?;
    Ok(if files.is_empty() {
        LintResponse::Clean
    } else {
        LintResponse::Hits
    })
}

fn run(
    input: Input,
    dry_run: bool,
    format: Option<Format>,
    config: Config,
) -> AppError<LintResponse> {
    let format = match format {
        Some(format) => format,
        None => config.output.format,
    };
    let file_rules = &config.rules.files;
    let stdout = FilePath::from(file_rules.stdout.as_ref());
    let (stdin, paths) = if input.stdin {
        let source = ConsoleRepo::read_stdin(
            input
                .stdin_filename
                .map_or_else(|| FilePath::from(file_rules.stdin.as_ref()), FilePath),
            file_rules.byte_order_mark,
        )?;
        (Some(source), Vec::new())
    } else {
        (None, walk(input, &config)?)
    };
    let lint = build(config)?;
    let lexers = Memo::default();
    let rules = &lint.rules;
    if let Some(source) = stdin {
        let cuts = LintService::cuts(&lint, &lexers, &source.path, &source.text)?;
        if dry_run {
            return report(&lint, vec![(source, cuts)], format, stdout);
        }
        let mut text = Strip::apply(
            &source.text,
            &cuts,
            rules.text.newline,
            &rules.comments.space,
        );
        ConsoleRepo::text(stdout, &text.take())?;
        return Ok(LintResponse::Clean);
    }
    let mut found = Vec::new();
    for path in paths {
        if lint.target(&path).is_some() {
            let source = FileRepo::read(path)?;
            let cuts = LintService::cuts(&lint, &lexers, &source.path, &source.text)?;
            if !cuts.is_empty() {
                found.push((source, cuts));
            }
        }
    }
    if dry_run {
        return report(&lint, found, format, stdout);
    }
    let (files, mut comments) = (found.len(), usize::MIN);
    for (source, cuts) in found {
        comments += cuts.len();
        let mut text = Strip::apply(
            &source.text,
            &cuts,
            rules.text.newline,
            &rules.comments.space,
        );
        FileRepo::save(Source {
            path: source.path,
            text: text.take(),
        })?;
    }
    Log::cut(comments, files);
    Ok(LintResponse::Clean)
}
