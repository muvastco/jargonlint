use crate::domain::{Lint, Strip};
use crate::infra::{LintResponse, Log, Memo, Report};
use crate::models::{
    AppError, Config, Cut, FileHits, FilePath, Format, Input, Lexer, Overrides, Source, Str,
    StripRequest,
};
use crate::repos::{ConsoleRepo, FileRepo, SettingsRepo};
use crate::services::lint_service::{build, config, walk};
use crate::services::{LintService, ParseService};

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
            let next = Strip::apply(&out, &cuts, rules.text.newline, &comments.space).take();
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
    mut config: Config,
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
        config.files.include = config
            .comments
            .strip
            .iter()
            .flat_map(|target| target.include.iter().map(|glob| Str::from(glob.as_ref())))
            .collect();
        (None, walk(input, &config)?)
    };
    let lint = build(config)?;
    let lexers = Memo::default();
    if let Some(source) = stdin {
        let cuts = LintService::cuts(&lint, &lexers, &source.path, &source.text)?;
        let done = StripService::until_done(&lint, &lexers, &source.path, &source.text, &cuts)?;
        if done.is_none() {
            Log::kept(&source.path);
        }
        if dry_run {
            let picked = done.map_or_else(Vec::new, |_done| vec![(source, cuts)]);
            return report(&lint, picked, format, stdout);
        }
        let Some((_count, text)) = done else {
            ConsoleRepo::text(stdout, &source.text)?;
            return Ok(LintResponse::Hits);
        };
        ConsoleRepo::text(stdout, &text)?;
        return Ok(LintResponse::Clean);
    }
    let (mut broken, mut kept) = (false, false);
    let mut found = Vec::new();
    for path in paths {
        if lint.target(&path).is_some() {
            let source = match FileRepo::read_if_text(path) {
                Ok(Some(source)) => source,
                Ok(None) => continue,
                Err(error) => {
                    Log::failed(&error);
                    broken = true;
                    continue;
                }
            };
            let cuts = LintService::cuts(&lint, &lexers, &source.path, &source.text)?;
            if cuts.is_empty() {
                continue;
            }
            if let Some(done) =
                StripService::until_done(&lint, &lexers, &source.path, &source.text, &cuts)?
            {
                found.push((source, cuts, done));
            } else {
                Log::kept(&source.path);
                kept = true;
            }
        }
    }
    let response = if dry_run {
        let picked = found
            .into_iter()
            .map(|(source, cuts, _done)| (source, cuts))
            .collect();
        report(&lint, picked, format, stdout)?
    } else {
        let (files, mut comments) = (found.len(), usize::MIN);
        for (source, _cuts, (count, text)) in found {
            comments += count;
            FileRepo::save(Source {
                path: source.path,
                text,
            })?;
        }
        Log::cut(comments, files);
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
