use crate::domain::{Branch, Commit, FileHitSet, Report};
use crate::model::{
    AppError, BranchRequest, Builtin, CommitRequest, Config, FileConfig, Format, Hit, Input,
    LintResponse, OverrideSet, PickConfig, RunError, Source,
};
use crate::repo::{ConsoleRepo, FileRepo, GitRepo, SettingsRepo};
use crate::service::LintService;
use crate::service::lint_service::{build, config, pair};
use crate::shared::{FilePath, Memo, PickTree, Str};

#[derive(Debug)]
pub struct GitService;

impl GitService {
    pub(crate) fn branch(request: BranchRequest) -> LintResponse {
        let BranchRequest {
            format,
            input,
            name,
        } = request;
        serve(input, |_input, builtin, config| {
            branch(name, format, builtin, config)
        })
    }

    pub(crate) fn commit(request: CommitRequest) -> LintResponse {
        let CommitRequest {
            format,
            input,
            range,
        } = request;
        serve(input, |input, builtin, config| {
            commit((input, range), format, builtin, config)
        })
    }
}

fn branch(
    name: Option<Str>,
    format: Option<Format>,
    builtin: &Builtin,
    config: Config,
) -> AppError<LintResponse> {
    let name = match name {
        Some(name) => name,
        None => Str::from(GitRepo::run(&builtin.git.branch.current, None)?.trim()),
    };
    if name.is_empty() {
        return Err(RunError::NoBranch);
    }
    let format = match format {
        Some(format) => format,
        None => config.output.format,
    };
    let lint = build(config)?;
    let git = &lint.config.git;
    Branch::check_cases(&git.branch, &lint)?;
    let path = FilePath::from(name.as_ref());
    let mut files = Vec::with_capacity(usize::MIN);
    if !PickTree::new(&lint.config.files, &git.branch.skip, &[])?.matches(&path) {
        let text = &lint.config.words;
        let hits = Branch::check(&git.branch, &lint, &name)
            .into_iter()
            .map(|problem| Hit {
                line: text.first_line,
                col: text.first_col,
                problem,
            })
            .collect();
        files.push(FileHitSet::new(path, hits));
    }
    print(files, format, &lint.config.files)
}

fn commit(
    (mut input, range): (Input, Option<Str>),
    format: Option<Format>,
    builtin: &Builtin,
    mut config: Config,
) -> AppError<LintResponse> {
    let files = &config.files;
    let template = !input.stdin && range.is_none();
    let sources: Vec<Source> = if input.stdin {
        vec![ConsoleRepo::read_stdin(
            FilePath::from(files.stdin.as_ref()),
            files.byte_order_mark,
            config.skip.larger_than_bytes,
        )?]
    } else if let Some(range) = range {
        Commit::split(&GitRepo::run(&builtin.git.commit.log, Some(&range))?)
            .into_iter()
            .map(|(label, text)| Source {
                path: FilePath::from(label),
                text: Str::from(text),
            })
            .collect()
    } else {
        match input.paths.pop() {
            Some(path) => vec![FileRepo::read(FilePath(path))?],
            None => Vec::with_capacity(usize::MIN),
        }
    };
    let format = match format {
        Some(format) => format,
        None => config.output.format,
    };
    let globs =
        |list: &[Str]| -> Vec<Str> { list.iter().map(|glob| Str::from(glob.as_ref())).collect() };
    config.grade.check = globs(&config.git.commit.check);
    config.text = PickConfig {
        check: globs(&config.git.commit.check),
        skip: Vec::with_capacity(usize::MIN),
    };
    config.comments.strip.clear();
    let lint = build(config)?;
    let git = &lint.config.git;
    let lexers = Memo::default();
    let mut found = Vec::with_capacity(sources.len());
    for source in sources {
        let text = if template {
            Commit::clean(&git.commit, &lint.config.words, &source.text)
        } else {
            source.text
        };
        let path = FilePath::from(git.commit.file.as_ref());
        let mut file = LintService::check(&lint, &lexers, path, &text)?;
        Commit::check(&git.commit, &lint.config.words, &text, &mut file.hits);
        file.path = source.path;
        found.push(file);
    }
    pair(&mut found);
    print(found, format, &lint.config.files)
}

fn print(
    mut files: Vec<FileHitSet<'_>>,
    format: Format,
    rules: &FileConfig,
) -> AppError<LintResponse> {
    files.retain(|file| !file.hits.is_empty());
    ConsoleRepo::print(
        rules,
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

fn serve<Run>(mut input: Input, run: Run) -> LintResponse
where
    Run: FnOnce(Input, &Builtin, Config) -> AppError<LintResponse>,
{
    let builtin = match SettingsRepo::builtin() {
        Ok(builtin) => builtin,
        Err(error) => {
            ConsoleRepo::failed(error);
            return LintResponse::Broken;
        }
    };
    let config = match config(&mut input, OverrideSet::default(), &builtin) {
        Ok(config) => config,
        Err(error) => {
            ConsoleRepo::failed(error);
            return LintResponse::Failed(builtin.exit_failed);
        }
    };
    let failed = config.output.exit_failed;
    match run(input, &builtin, config) {
        Ok(response) => response,
        Err(error) => {
            ConsoleRepo::failed(error);
            LintResponse::Failed(failed)
        }
    }
}
