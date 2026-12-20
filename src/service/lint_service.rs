use crate::domain::{
    Casing, FileHitSet, FileList, Lint, Naming, Parsing, Report, Strip, TermLookup, WordTreeLookup,
};
use crate::model::{
    AppError, Builtin, Config, Cut, FileConfig, Format, GradeRuleSet, Hit, Input, Lexer,
    LintRequest, LintResponse, OverrideSet, Problem, RunError, StripTarget, TermSet,
};
use crate::repo::{
    ConsoleRepo, FileRepo, ParserRepo, PosRepo, SettingsRepo, SyllableRepo, WordTreeRepo,
};
use crate::service::ParseService;
use crate::shared::{
    ConfigCheck, Deserialization, FilePath, Map, Memo, NonZeroUsize, Num, Parallelism, PickTree,
    Set, Str,
};

#[derive(Debug)]
pub struct LintService;

impl LintService {
    pub fn build(config: Config) -> AppError<Lint> {
        build(config)
    }

    pub fn check<'lint>(
        lint: &'lint Lint,
        lexers: &Memo<Lexer>,
        path: FilePath,
        text: &str,
    ) -> AppError<FileHitSet<'lint>> {
        let spans = ParseService::spans(lexers, &path, text, &lint.config.syntax)?;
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
            return Ok(Vec::with_capacity(usize::MIN));
        };
        let config = &lint.config;
        let comments =
            ParseService::comments(lexers, path, text, &config.syntax, &config.comments)?;
        Ok(Strip::select(
            text,
            comments,
            target,
            &lint.config.comments.keep,
            config.words.newline,
        ))
    }

    pub(crate) fn lint(request: LintRequest) -> LintResponse {
        let builtin = match SettingsRepo::builtin() {
            Ok(builtin) => builtin,
            Err(error) => {
                ConsoleRepo::failed(error);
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
        let output_file = output_file.map(FileRepo::absolute);
        let config = match config(&mut input, overrides, &builtin) {
            Ok(config) => config,
            Err(error) => {
                ConsoleRepo::failed(error);
                return LintResponse::Failed(builtin.exit_failed);
            }
        };
        let failed = config.output.exit_failed;
        if list_files {
            return match list(input, &config) {
                Ok(()) => LintResponse::Clean,
                Err(error) => {
                    ConsoleRepo::failed(error);
                    LintResponse::Failed(failed)
                }
            };
        }
        match run(format, input, output_file, config) {
            Ok(response) => response,
            Err(error) => {
                ConsoleRepo::failed(error);
                LintResponse::Failed(failed)
            }
        }
    }
}

const fn apply(config: &mut Config, overrides: OverrideSet) {
    let OverrideSet {
        max_grade,
        skip_sentences_shorter_than,
        skip_words_shorter_than,
        skip_words_longer_than,
        cut_quotes_longer_than,
        formulas_over_grade,
    } = overrides;
    let grade = &mut config.grade;
    if let Some(max_grade) = max_grade {
        grade.max = max_grade;
    }
    if let Some(skip_sentences_shorter_than) = skip_sentences_shorter_than {
        grade.skip_sentences_shorter_than = skip_sentences_shorter_than;
    }
    if let Some(formulas_over_grade) = formulas_over_grade {
        grade.formulas_over = formulas_over_grade;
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

pub(crate) fn build(mut config: Config) -> AppError<Lint> {
    let terms = term_set(&config);
    let grade = &config.grade;
    let grade_rules = if grade.check.is_empty() {
        None
    } else {
        Some(GradeRuleSet {
            include: PickTree::new(&config.files, &grade.check, &[])?,
            max_file_bytes: grade.max_file_bytes,
            max_grade: Num(grade.max.0),
            max_negative_words: grade.max_negative_words,
            max_words: grade.max_words,
            skip_sentences_shorter_than: grade.skip_sentences_shorter_than,
            formulas_over_grade: grade.formulas_over,
        })
    };
    let name_pick = PickTree::new(&config.files, &config.name.check, &config.name.skip)?;
    let text_pick = PickTree::new(&config.files, &config.text.check, &config.text.skip)?;
    let strip = config
        .comments
        .strip
        .drain(..)
        .map(|target| {
            Ok(StripTarget {
                files: PickTree::new(&config.files, &target.check, &target.skip)?,
                keep: target.keep,
                place: target.place,
                kind: target.kind,
                form: target.form,
            })
        })
        .collect::<AppError<_>>()?;
    Ok(Lint {
        dictionary: SyllableRepo::dictionary(),
        grade_rules,
        name_pick,
        size_pick: PickTree::new(&config.files, &config.grade.size_check, &[])?,
        strip,
        symbol_pick: PickTree::new(&config.files, &config.symbols.check, &[])?,
        symbols: config.symbols.allowed.iter().copied().collect(),
        terms,
        text_pick,
        words: config
            .words
            .common
            .iter()
            .chain(&config.words.terms)
            .map(|word| Str::lowercase(word))
            .collect(),
        config,
    })
}

pub(crate) fn config(
    input: &mut Input,
    overrides: OverrideSet,
    builtin: &Builtin,
) -> AppError<Config> {
    find_config(input, &builtin.files, true)?;
    let user = match input.config.take() {
        Some(path) => FileRepo::read(FilePath(path))?,
        None => FileRepo::read_or_empty(FilePath::from(builtin.files.config.as_ref()))?,
    };
    let (mut config, _) = Deserialization::layered(SettingsRepo::defaults(), &builtin.files, user)?;
    apply(&mut config, overrides);
    if config.git.commit.log != builtin.git.commit.log
        || config.git.branch.current != builtin.git.branch.current
    {
        return Err(RunError::GitFixed);
    }
    ConfigCheck::run(&config)?;
    Casing::check_names(&config.path)?;
    config.skip.paths.append(&mut input.ignore_patterns);
    Ok(config)
}

pub(crate) fn content(roots: &[FilePath], config: &Config) -> AppError<Vec<FilePath>> {
    let files = &config.files;
    let exclude = PickTree::new(files, &[], &config.skip.paths)?;
    let picks = [
        PickTree::new(files, &config.text.check, &config.text.skip)?,
        PickTree::new(files, &config.name.check, &config.name.skip)?,
    ];
    FileRepo::walk(
        exclude,
        &picks,
        (files, &config.skip, config.threads),
        roots,
    )
}

const fn exit(clean: bool) -> LintResponse {
    if clean {
        LintResponse::Clean
    } else {
        LintResponse::Hits
    }
}

pub(crate) fn find_config(input: &mut Input, files: &FileConfig, here_only: bool) -> AppError<()> {
    if matches!(input.paths.as_slice(), [one] if one.to_str() == Some(files.stdout.as_ref())) {
        input.paths.clear();
        input.stdin = true;
    }
    let inside = match input.config.take() {
        Some(path) => {
            let (full, inside) = FileRepo::move_into_config(path)?;
            input.config = Some(full);
            inside
        }
        None => FileRepo::find_config(&files.config, &files.git)?,
    };
    let Some(inside) = inside else {
        return Ok(());
    };
    input.paths = input
        .paths
        .drain(..)
        .map(|path| FilePath::rebase(&inside, path))
        .collect();
    input.stdin_filename = input
        .stdin_filename
        .take()
        .map(|path| FilePath::rebase(&inside, path));
    if here_only && input.paths.is_empty() {
        input.paths.push(inside);
    }
    Ok(())
}

fn list(input: Input, config: &Config) -> AppError<()> {
    let mut paths = walk(input, config)?;
    paths.sort();
    ConsoleRepo::print(&config.files, &FileList(&paths))
}

pub(crate) fn merge<'lint>(files: &mut Vec<FileHitSet<'lint>>, named: Vec<FileHitSet<'lint>>) {
    files.extend(named);
    files.sort_by(|left, right| left.path.order(&right.path));
    files.dedup_by(|next, kept| {
        let same = next.path == kept.path;
        if same {
            kept.hits.append(&mut next.hits);
            kept.hits.sort();
        }
        same
    });
}

fn named<'config>(
    roots: &[FilePath],
    config: &'config Config,
) -> AppError<(Naming<'config>, Vec<(FilePath, bool)>)> {
    let settings = &config.path;
    let file_config = &config.files;
    let mut naming = Naming::new(config, PosRepo::parts_of_speech(), FileRepo::here())?;
    if settings.check.is_empty() {
        return Ok((naming, Vec::with_capacity(usize::MIN)));
    }
    let skip: Vec<Str> = config
        .skip
        .paths
        .iter()
        .chain(&settings.skip)
        .map(|glob| Str::from(glob.as_ref()))
        .collect();
    let exclude = PickTree::new(file_config, &[], &skip)?;
    let include = PickTree::new(file_config, &settings.check, &[])?;
    let found = FileRepo::names(
        exclude,
        &include,
        (file_config, &config.skip, config.threads),
        roots,
    )?;
    naming.hold(&found);
    Ok((naming, found))
}

fn names(roots: &[FilePath], config: &Config) -> AppError<Vec<FileHitSet<'static>>> {
    let (naming, found) = named(roots, config)?;
    let (checked, keys): (Vec<_>, Vec<_>) =
        Parallelism::map(config.threads, found.iter().collect(), |(path, folder)| {
            (naming.check(path, *folder), naming.key(path))
        })
        .into_iter()
        .unzip();
    let clashes = Naming::clashes(keys);
    let mut clashes = clashes.into_iter().peekable();
    let text = &config.words;
    let mut files = Vec::with_capacity(usize::MIN);
    for (index, ((path, _folder), named)) in found.into_iter().zip(checked).enumerate() {
        let mut problems: Vec<Problem<'static>> = named.into_iter().collect();
        while let Some((_at, problem)) = clashes.next_if(|(at, _problem)| *at == index) {
            problems.push(problem);
        }
        if problems.is_empty() {
            continue;
        }
        let hits = problems
            .into_iter()
            .map(|problem| Hit {
                line: text.first_line,
                col: text.first_col,
                problem,
            })
            .collect();
        files.push(FileHitSet::new(path, hits));
    }
    Ok(files)
}

pub(crate) fn pair(files: &mut Vec<FileHitSet<'_>>) {
    let pairs: Set<(Str, Str)> = files
        .iter()
        .flat_map(|file| &file.hits)
        .filter_map(|hit| {
            if let Problem::Term { term, word } = &hit.problem {
                Some((Str::from(term.as_ref()), Str::from(word.as_ref())))
            } else {
                None
            }
        })
        .collect();
    for file in files.iter_mut() {
        let heads = file.heads.split_off(usize::MIN);
        file.hits.extend(heads.into_iter().filter(|head| {
            matches!(&head.problem, Problem::Term { term, word }
                if pairs.contains(&(Str::from(term.as_ref()), Str::from(word.as_ref()))))
        }));
        file.hits.sort();
    }
    files.retain(|file| !file.hits.is_empty());
}

pub(crate) fn path_words(
    roots: &[FilePath],
    config: &Config,
) -> AppError<Vec<(FilePath, Vec<Str>)>> {
    let (naming, found) = named(roots, config)?;
    Ok(found
        .into_iter()
        .map(|(path, folder)| {
            let words = naming.words(&path, folder);
            (path, words)
        })
        .collect())
}

fn report(
    files: &[FileHitSet<'_>],
    format: Format,
    output: Option<FilePath>,
    file_config: &FileConfig,
) -> AppError<bool> {
    let report = Report { files, format };
    match output {
        Some(path) => FileRepo::write(path, &report)?,
        None => ConsoleRepo::print(file_config, &report)?,
    }
    Ok(files.is_empty())
}

pub(crate) fn roots(input: Input, files: &FileConfig) -> AppError<Vec<FilePath>> {
    if input.paths.is_empty() {
        return FileRepo::roots(&files.paths);
    }
    input
        .paths
        .into_iter()
        .filter_map(|path| {
            let path = FilePath(path);
            if FileRepo::exists(&path) {
                Some(Ok(path))
            } else if FileRepo::is_link(&path) {
                None
            } else {
                Some(Err(RunError::Missing {
                    glob: path.has_any(&files.glob_chars),
                    path,
                }))
            }
        })
        .collect()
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
    let file_config = &config.files;
    let mut files = Vec::with_capacity(usize::MIN);
    if input.stdin {
        let source = ConsoleRepo::read_stdin(
            input
                .stdin_filename
                .map_or_else(|| FilePath::from(file_config.stdin.as_ref()), FilePath),
            file_config.byte_order_mark,
            config.skip.larger_than_bytes,
        )?;
        let lint = build(config)?;
        files.push(LintService::check(
            &lint,
            &Memo::default(),
            source.path,
            &source.text,
        )?);
        pair(&mut files);
        return Ok(exit(report(&files, format, output, &lint.config.files)?));
    }
    let roots = roots(input, &config.files)?;
    let (named, paths) = Parallelism::both(|| names(&roots, &config), || content(&roots, &config));
    let (named, paths) = (named?, paths?);
    let failed = config.output.exit_failed;
    let (bom, binary) = (config.files.byte_order_mark, config.files.binary_bytes);
    let threads = config.threads;
    let lint = build(config)?;
    let lexers = Memo::default();
    ParserRepo::fetch_all(
        &lexers,
        paths
            .iter()
            .map(|path| Parsing::language(path, <&str>::default(), &lint.config.syntax))
            .collect::<AppError<Vec<_>>>()?
            .into_iter()
            .flatten()
            .collect(),
        &lint.config.syntax,
        threads,
    )?;
    let checked = Parallelism::map(threads, paths, |path| {
        let source = match FileRepo::read_text(path, bom, binary) {
            Ok(Some(source)) => source,
            Ok(None) => return Ok(None),
            Err(RunError::Encoding { path }) => {
                return Ok(Some(FileHitSet::new(
                    path,
                    vec![Hit {
                        line: lint.config.words.first_line,
                        col: lint.config.words.first_col,
                        problem: Problem::Encoding,
                    }],
                )));
            }
            Err(error) => return Err(error),
        };
        LintService::check(&lint, &lexers, source.path, &source.text).map(Some)
    });
    let mut broken = false;
    for found in checked {
        match found {
            Ok(Some(found)) if !found.hits.is_empty() || !found.heads.is_empty() => {
                files.push(found);
            }
            Ok(_clean) => {}
            Err(error) => {
                ConsoleRepo::failed(error);
                broken = true;
            }
        }
    }
    pair(&mut files);
    merge(&mut files, named);
    let clean = report(&files, format, output, &lint.config.files)?;
    Ok(if broken {
        LintResponse::Failed(failed)
    } else {
        exit(clean)
    })
}

fn term_set(config: &Config) -> Option<TermSet> {
    let terms = &config.words.terms;
    if terms.is_empty() {
        return None;
    }
    let tree = WordTreeRepo::tree();
    let lookup = TermLookup {
        terms: &config.terms,
        words: &config.words,
        tree,
    };
    let stems: Vec<Str> = terms.iter().map(|term| lookup.stem(term)).collect();
    let words: Set<Str> = stems.iter().map(|term| Str::from(term.as_ref())).collect();
    let prune = &config.prune;
    let mut synonyms = Map::with_capacity(usize::MIN);
    for term in &stems {
        let senses = WordTreeLookup(tree).senses(term).count();
        for sense in WordTreeLookup(tree).senses(term).filter(|sense| {
            sense.number == NonZeroUsize::MIN.get()
                && WordTreeLookup(tree)
                    .pos(sense.set)
                    .is_some_and(|pos| prune.merge_pos.iter().any(|kind| kind.as_ref() == pos))
        }) {
            for (word, number) in WordTreeLookup(tree).words(sense.set) {
                if number == NonZeroUsize::MIN.get()
                    && !words.contains(word)
                    && WordTreeLookup(tree).senses(word).count().min(senses) <= prune.max_senses
                {
                    let _kept = synonyms
                        .entry(Str::from(word))
                        .or_insert_with(|| Str::from(term.as_ref()));
                }
            }
        }
    }
    Some(TermSet {
        synonyms,
        tree,
        words,
    })
}

pub(crate) fn walk(input: Input, config: &Config) -> AppError<Vec<FilePath>> {
    content(&roots(input, &config.files)?, config)
}
