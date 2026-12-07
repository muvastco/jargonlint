use crate::domain::{Lint, Parsing, Strip};
use crate::infra::{
    ConfigCheck, Deserialization, FileList, LintResponse, Log, Memo, Parallelism, Report,
};
use crate::models::{
    AppError, Builtin, Config, Cut, FileHits, FilePath, Format, GradeRules, Input, Lexer,
    LintRequest, Overrides, Str, StripTarget, Traversal,
};
use crate::repos::{ConsoleRepo, FileRepo, ParserRepo, SettingsRepo, SyllableRepo};
use crate::services::ParseService;

#[derive(Debug)]
pub struct LintService;

impl LintService {
    pub fn check<'lint>(
        lint: &'lint Lint,
        lexers: &Memo<Lexer>,
        path: FilePath,
        text: &str,
    ) -> AppError<FileHits<'lint>> {
        let spans = ParseService::spans(lexers, &path, text, &lint.rules.syntax)?;
        let cuts = Self::cuts(lint, lexers, &path, text)?;
        Ok(lint.check(path, text, &spans, &cuts))
    }

    pub fn cuts(
        lint: &Lint,
        lexers: &Memo<Lexer>,
        path: &FilePath,
        text: &str,
    ) -> AppError<Vec<Cut>> {
        let Some(target) = lint.target(path) else {
            return Ok(Vec::new());
        };
        let rules = &lint.rules;
        let comments = ParseService::comments(lexers, path, text, &rules.syntax, &rules.comments)?;
        Ok(Strip::select(
            text,
            comments,
            target,
            &lint.keep,
            rules.text.newline,
        ))
    }

    pub(crate) fn lint(request: LintRequest) -> LintResponse {
        let builtin = match SettingsRepo::builtin() {
            Ok(builtin) => builtin,
            Err(error) => {
                Log::failed(&error);
                return LintResponse::Broken;
            }
        };
        let LintRequest {
            format,
            mut input,
            list_files,
            output_file,
            overrides,
            command: _unused,
        } = request;
        let config = match config(&mut input, overrides, &builtin) {
            Ok(config) => config,
            Err(error) => {
                Log::failed(&error);
                return LintResponse::Failed(builtin.exit_failed);
            }
        };
        let failed = config.rules.exit_failed;
        if list_files {
            return match list(input, &config) {
                Ok(()) => LintResponse::Clean,
                Err(error) => {
                    Log::failed(&error);
                    LintResponse::Failed(failed)
                }
            };
        }
        match run(format, input, output_file.map(FilePath), config) {
            Ok(response) => response,
            Err(error) => {
                Log::failed(&error);
                LintResponse::Failed(failed)
            }
        }
    }
}

const fn apply(config: &mut Config, overrides: Overrides) {
    let Overrides {
        max_grade,
        skip_sentences_shorter_than,
        skip_words_shorter_than,
        skip_words_longer_than,
        cut_quotes_longer_than,
        formulas_over_grade,
    } = overrides;
    let readability = &mut config.readability;
    if let Some(max_grade) = max_grade {
        readability.max_grade = max_grade;
    }
    if let Some(skip_sentences_shorter_than) = skip_sentences_shorter_than {
        readability.skip_sentences_shorter_than = skip_sentences_shorter_than;
    }
    if let Some(formulas_over_grade) = formulas_over_grade {
        readability.formulas_over_grade = formulas_over_grade;
    }
    if let Some(skip_words_shorter_than) = skip_words_shorter_than {
        config.words.skip_shorter_than = skip_words_shorter_than;
    }
    if let Some(skip_words_longer_than) = skip_words_longer_than {
        config.words.skip_longer_than = skip_words_longer_than;
    }
    if let Some(cut_quotes_longer_than) = cut_quotes_longer_than {
        config.output.cut_quotes_longer_than = cut_quotes_longer_than;
    }
}

pub(crate) fn build(config: Config) -> AppError<Lint> {
    let readability = config.readability;
    let rules = config.rules;
    let grade_rules = if readability.include.is_empty() {
        None
    } else {
        Some(GradeRules {
            include: Traversal::new(&rules.files, &readability.include, &[])?,
            max_file_bytes: readability.max_file_bytes,
            max_grade: readability.max_grade,
            max_negative_words: readability.max_negative_words,
            max_words: readability.max_words,
            skip_sentences_shorter_than: readability.skip_sentences_shorter_than,
            formulas_over_grade: readability.formulas_over_grade,
        })
    };
    let strip = config
        .comments
        .strip
        .into_iter()
        .map(|target| {
            Ok(StripTarget {
                files: Traversal::new(&rules.files, &target.include, &target.exclude)?,
                keep: target.keep,
                place: target.place,
                kind: target.kind,
                form: target.form,
            })
        })
        .collect::<AppError<_>>()?;
    Ok(Lint {
        dictionary: SyllableRepo::dictionary(),
        skip_words_shorter_than: config.words.skip_shorter_than,
        skip_words_longer_than: config.words.skip_longer_than,
        grade_rules,
        keep: config.comments.keep,
        rules,
        strip,
        cut_quotes_longer_than: config.output.cut_quotes_longer_than,
        symbols: config.symbols.allowed.into_iter().collect(),
        syntax: config.syntax,
        words: config
            .words
            .allowed
            .iter()
            .map(|word| Str::lowercase(word))
            .collect(),
    })
}

pub(crate) fn config(
    input: &mut Input,
    overrides: Overrides,
    builtin: &Builtin,
) -> AppError<Config> {
    let user = match input.config.take() {
        Some(path) => FileRepo::read(FilePath(path))?,
        None => FileRepo::read_or_empty(FilePath::from(builtin.files.config.as_ref()))?,
    };
    let (mut config, _) = Deserialization::layered(SettingsRepo::defaults(), user)?;
    apply(&mut config, overrides);
    ConfigCheck::run(&config)?;
    config.files.exclude.append(&mut input.ignore_patterns);
    Ok(config)
}

const fn exit(clean: bool) -> LintResponse {
    if clean {
        LintResponse::Clean
    } else {
        LintResponse::Hits
    }
}

fn list(input: Input, config: &Config) -> AppError<()> {
    let mut paths = walk(input, config)?;
    paths.sort();
    let stdout = FilePath::from(config.rules.files.stdout.as_ref());
    ConsoleRepo::files(stdout, &FileList(&paths))
}

fn report(
    files: &[FileHits<'_>],
    format: Format,
    output: Option<FilePath>,
    stdout: FilePath,
) -> AppError<bool> {
    let report = Report { files, format };
    match output {
        Some(path) => FileRepo::write(path, &report)?,
        None => ConsoleRepo::stdout(stdout, &report)?,
    }
    Ok(files.is_empty())
}

fn run(
    format: Option<Format>,
    input: Input,
    output: Option<FilePath>,
    config: Config,
) -> AppError<LintResponse> {
    let format = match format {
        Some(format) => format,
        None => config.output.format,
    };
    let file_rules = &config.rules.files;
    let stdout = FilePath::from(file_rules.stdout.as_ref());
    let mut files = Vec::new();
    if input.stdin {
        let source = ConsoleRepo::read_stdin(
            input
                .stdin_filename
                .map_or_else(|| FilePath::from(file_rules.stdin.as_ref()), FilePath),
            file_rules.byte_order_mark,
        )?;
        let lint = build(config)?;
        let found = LintService::check(&lint, &Memo::default(), source.path, &source.text)?;
        if !found.hits.is_empty() {
            files.push(found);
        }
        return Ok(exit(report(&files, format, output, stdout)?));
    }
    let paths = walk(input, &config)?;
    let failed = config.rules.exit_failed;
    let bom = config.rules.files.byte_order_mark;
    let lint = build(config)?;
    let lexers = Memo::default();
    ParserRepo::fetch_all(
        &lexers,
        paths
            .iter()
            .map(|path| Parsing::language(path, <&str>::default(), &lint.rules.syntax))
            .collect::<AppError<Vec<_>>>()?
            .into_iter()
            .flatten()
            .collect(),
        &lint.rules.syntax,
    )?;
    let checked = Parallelism::map(paths, |path| {
        let source = FileRepo::read_text(path, bom)?;
        LintService::check(&lint, &lexers, source.path, &source.text)
    });
    let mut broken = false;
    for found in checked {
        match found {
            Ok(found) if !found.hits.is_empty() => files.push(found),
            Ok(_clean) => {}
            Err(error) => {
                Log::failed(&error);
                broken = true;
            }
        }
    }
    files.sort_by(|left, right| left.path.cmp(&right.path));
    let clean = report(&files, format, output, stdout)?;
    Ok(if broken {
        LintResponse::Failed(failed)
    } else {
        exit(clean)
    })
}

pub(crate) fn walk(input: Input, config: &Config) -> AppError<Vec<FilePath>> {
    let file_rules = &config.rules.files;
    let roots: Vec<FilePath> = if input.paths.is_empty() {
        file_rules
            .paths
            .iter()
            .map(|path| FilePath::from(path.as_ref()))
            .collect()
    } else {
        input.paths.into_iter().map(FilePath).collect()
    };
    let exclude = Traversal::new(file_rules, &[], &config.files.exclude)?;
    let include = Traversal::new(file_rules, &config.files.include, &[])?;
    FileRepo::walk(exclude, &include, file_rules, &config.files, &roots)
}
