use crate::domain::{FileHitSet, Lint, Report, Strip};
use crate::model::{
    AppError, Config, Cut, Format, Input, Lexer, LintResponse, OverrideSet, RunError, Source,
    StripFile, StripRequest,
};
use crate::repo::{ConsoleRepo, FileRepo, SettingsRepo};
use crate::service::lint_service::{build, config, walk};
use crate::service::{LintService, ParseService};
use crate::shared::{FilePath, Memo, Parallelism, Str};

#[derive(Debug)]
pub struct StripService;

impl StripService {
    pub(crate) fn strip(request: StripRequest) -> LintResponse {
        let builtin = match SettingsRepo::builtin() {
            Ok(builtin) => builtin,
            Err(error) => {
                ConsoleRepo::failed(error);
                return LintResponse::Broken;
            }
        };
        let StripRequest {
            mut input,
            dry_run,
            format,
        } = request;
        let config = match config(&mut input, OverrideSet::default(), &builtin) {
            Ok(config) => config,
            Err(error) => {
                ConsoleRepo::failed(error);
                return LintResponse::Failed(builtin.exit_failed);
            }
        };
        let failed = config.rules.exit_failed;
        match run(input, dry_run, format, config) {
            Ok(response) => response,
            Err(error) => {
                ConsoleRepo::failed(error);
                LintResponse::Failed(failed)
            }
        }
    }

    pub fn until_done(
        lint: &Lint,
        lexers: &Memo<Lexer>,
        path: &FilePath,
        text: &str,
        first: &[Cut],
    ) -> AppError<Option<(usize, Str)>> {
        let rules = &lint.rules;
        let (syntax, comments) = (&rules.syntax, &rules.comments);
        let mut count = usize::MIN;
        let mut out = Str::from(text);
        let mut cuts = first.to_vec();
        while !cuts.is_empty() {
            let next = Strip::apply(&out, &cuts, &rules.words, &comments.space).take();
            if Strip::solid(&next) >= Strip::solid(&out) {
                return Ok(None);
            }
            let after = ParseService::code(lexers, path, &next, syntax, comments)?;
            let space_text = Strip::space(&out, &cuts, &comments.space);
            if after != ParseService::code(lexers, path, &out, syntax, comments)?
                && after != ParseService::code(lexers, path, space_text.as_str(), syntax, comments)?
            {
                return Ok(None);
            }
            count += cuts.len();
            out = next;
            cuts = LintService::cuts(lint, lexers, path, &out)?;
        }
        Ok(Some((count, out)))
    }
}

fn file(
    lint: &Lint,
    lexers: &Memo<Lexer>,
    path: FilePath,
    bom: char,
) -> AppError<Option<StripFile>> {
    if lint.target(&path).is_none() || FileRepo::is_link(&path) {
        return Ok(None);
    }
    let Some(source) = FileRepo::read_if_text(path, bom, lint.rules.files.binary_bytes)? else {
        return Ok(None);
    };
    let cuts = LintService::cuts(lint, lexers, &source.path, &source.text)?;
    if cuts.is_empty() {
        return Ok(None);
    }
    let done = StripService::until_done(lint, lexers, &source.path, &source.text, &cuts)?;
    Ok(Some(StripFile { source, cuts, done }))
}

fn one(
    lint: &Lint,
    lexers: &Memo<Lexer>,
    source: Source,
    dry_run: bool,
    format: Format,
) -> AppError<LintResponse> {
    let cuts = LintService::cuts(lint, lexers, &source.path, &source.text)?;
    let done = StripService::until_done(lint, lexers, &source.path, &source.text, &cuts)?;
    let Some((_count, text)) = done else {
        ConsoleRepo::kept(&source.path);
        if !dry_run {
            ConsoleRepo::print(&lint.rules.files, &source.text)?;
        }
        return Ok(LintResponse::Hits);
    };
    if dry_run {
        return report(lint, vec![(source, cuts)], format);
    }
    ConsoleRepo::print(&lint.rules.files, &text)?;
    Ok(LintResponse::Clean)
}

fn report(lint: &Lint, found: Vec<(Source, Vec<Cut>)>, format: Format) -> AppError<LintResponse> {
    let files: Vec<FileHitSet<'_>> = found
        .into_iter()
        .filter(|(_source, cuts)| !cuts.is_empty())
        .map(|(source, cuts)| {
            let mut hits = Vec::with_capacity(usize::MIN);
            lint.comments(&source.text, &cuts, &mut hits);
            FileHitSet::new(source.path, hits)
        })
        .collect();
    ConsoleRepo::print(
        &lint.rules.files,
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
    mut config: Config,
) -> AppError<LintResponse> {
    let format = match format {
        Some(format) => format,
        None => config.output.format,
    };
    let file_rules = &config.rules.files;
    let (stdin, paths) = if input.stdin {
        let source = ConsoleRepo::read_stdin(
            input
                .stdin_filename
                .map_or_else(|| FilePath::from(file_rules.stdin.as_ref()), FilePath),
            file_rules.byte_order_mark,
            config.skip.larger_than_bytes,
        )?;
        (Some(source), Vec::with_capacity(usize::MIN))
    } else {
        config.name.check.clear();
        config.text.skip.clear();
        config.text.check = config
            .comments
            .strip
            .iter()
            .flat_map(|target| target.check.iter().map(|glob| Str::from(glob.as_ref())))
            .collect();
        (None, walk(input, &config)?)
    };
    let threads = config.threads;
    let lint = build(config)?;
    let lexers = Memo::default();
    if let Some(source) = stdin {
        return one(&lint, &lexers, source, dry_run, format);
    }
    let bom = lint.rules.files.byte_order_mark;
    let checked = Parallelism::map(threads, paths, |path| file(&lint, &lexers, path, bom));
    let (mut broken, mut kept) = (false, false);
    let mut found = Vec::with_capacity(usize::MIN);
    for one in checked {
        match one {
            Ok(Some(StripFile {
                source,
                cuts,
                done: Some(done),
            })) => found.push((source, cuts, done)),
            Ok(Some(StripFile {
                source,
                cuts: _cuts,
                done: None,
            })) => {
                ConsoleRepo::kept(&source.path);
                kept = true;
            }
            Ok(None) => {}
            Err(error) => {
                let unreadable = matches!(&error, RunError::Utf16 { path: _path });
                ConsoleRepo::failed(error);
                if unreadable {
                    kept = true;
                } else {
                    broken = true;
                }
            }
        }
    }
    let response = if dry_run {
        let picked = found
            .into_iter()
            .map(|(source, cuts, _done)| (source, cuts))
            .collect();
        report(&lint, picked, format)?
    } else {
        let mut counts = Vec::with_capacity(usize::MIN);
        for (source, _cuts, (count, text)) in found {
            if let Err(error) = FileRepo::save(Source {
                path: source.path,
                text,
            }) {
                ConsoleRepo::failed(error);
                broken = true;
            } else {
                counts.push(count);
            }
        }
        ConsoleRepo::cut(counts.iter().sum(), counts.len());
        LintResponse::Clean
    };
    Ok(if broken {
        LintResponse::Failed(lint.rules.exit_failed)
    } else if kept {
        LintResponse::Hits
    } else {
        response
    })
}
