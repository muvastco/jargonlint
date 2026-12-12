use crate::domain::ReadingLevel;
use crate::model::{
    AppError, Config, FilePath, InitRequest, Input, LintResponse, PruneFilter, RuleSet, RunError,
    Str, StrBuf, Tally,
};
use crate::repo::{FileRepo, SettingsRepo, WordRepo};
use crate::service::lint_service::{build, walk};
use crate::shared::{Deserialization, Log, Serialization, Traversal};

#[derive(Debug)]
pub struct InitService;

impl InitService {
    pub(crate) fn init(request: InitRequest) -> LintResponse {
        let rules = match SettingsRepo::rules() {
            Ok(rules) => rules,
            Err(error) => {
                Log::failed(error);
                return LintResponse::Broken;
            }
        };
        match run(request, &rules) {
            Ok(()) => LintResponse::Clean,
            Err(error) => {
                Log::failed(error);
                LintResponse::Failed(rules.exit_failed)
            }
        }
    }
}

fn presets(config: &Config) -> AppError<(Vec<Str>, Vec<Str>)> {
    let files = &config.rules.files;
    let exclude = Traversal::new(files, &[], &config.skip.paths)?;
    let every = Traversal::new(files, &files.every, &[])?;
    let roots: Vec<FilePath> = files
        .paths
        .iter()
        .map(|path| FilePath::from(path.as_ref()))
        .collect();
    let found = FileRepo::walk(
        exclude,
        &[every],
        (files, &config.skip, config.threads),
        &roots,
    )?;
    let mut sets: Vec<_> = config
        .rules
        .path
        .presets
        .iter()
        .filter(|(name, _set)| !files.init_presets_skip.contains(name))
        .collect();
    sets.sort_by(|left, right| left.0.cmp(right.0));
    let mut presets = Vec::with_capacity(usize::MIN);
    let mut globs = Vec::with_capacity(usize::MIN);
    let dot = config.rules.path.dot.as_ref();
    for (name, set) in sets {
        let mut ends: Vec<&Str> = set
            .paths
            .iter()
            .map(|(_path, scope)| scope)
            .chain([&set.scope])
            .flat_map(|scope| scope.ends.keys())
            .collect();
        let used = found.iter().any(|path| {
            path.ends()
                .iter()
                .any(|end| ends.iter().any(|known| known.as_ref() == *end))
        });
        if !used {
            continue;
        }
        presets.push(Str::from(name.as_ref()));
        ends.sort();
        ends.dedup();
        let covered = |end: &str| {
            ends.iter().any(|other| {
                end.strip_suffix(other.as_ref())
                    .is_some_and(|head| head.ends_with(dot))
            })
        };
        for end in ends.iter().filter(|end| !covered(end)) {
            let mut glob = StrBuf::new();
            glob.push_str(&files.end_glob);
            glob.push_str(end);
            let glob = glob.take();
            if !globs.contains(&glob) {
                globs.push(glob);
            }
        }
    }
    globs.sort();
    Ok((presets, globs))
}

fn run(request: InitRequest, rules: &RuleSet) -> AppError<()> {
    let target = match request.config {
        Some(path) => FilePath(FileRepo::move_into_config(path)?.0),
        None => FilePath::from(rules.files.config.as_ref()),
    };
    let (source, count) =
        Serialization::init(target, rules, SettingsRepo::defaults(), WordRepo::base())?;
    let (mut config, mut source) =
        Deserialization::layered(SettingsRepo::defaults(), &rules.files, source)?;
    let (presets, globs) = presets(&config)?;
    if !presets.is_empty() {
        let found = Serialization::path(source, rules, &presets, &globs)?;
        (config, source) = Deserialization::layered(SettingsRepo::defaults(), &rules.files, found)?;
    }
    let input = Input {
        config: None,
        ignore_patterns: Vec::with_capacity(usize::MIN),
        paths: Vec::with_capacity(usize::MIN),
        stdin: false,
        stdin_filename: None,
    };
    let paths = walk(input, &config)?;
    let (bom, binary) = (
        config.rules.files.byte_order_mark,
        config.rules.files.binary_bytes,
    );
    let lint = build(config)?;
    let mut tally = Tally::new(&lint.words);
    let mut skipped = Vec::with_capacity(usize::MIN);
    for path in paths {
        match FileRepo::read_text(path, bom, binary) {
            Ok(Some(text)) => lint.tally(&text.text, &mut tally),
            Ok(None) => {}
            Err(RunError::Read {
                path,
                source: _source,
            }) => {
                Log::skipped(&path);
                skipped.push(path);
            }
            Err(RunError::Encoding { path } | RunError::Utf16 { path }) => {
                Log::skipped(&path);
                skipped.push(path);
            }
            Err(error) => return Err(error),
        }
    }
    let source = if skipped.is_empty() {
        source
    } else {
        Serialization::skip(source, &lint.rules, &skipped)?
    };
    let none = Tally::new(&lint.words);
    let drop = tally.matching(
        &PruneFilter::default(),
        (&none, &none),
        &lint.rules.prune,
        |word| ReadingLevel::syllables(word, lint.dictionary, &lint.rules.syllables),
    );
    let (source, unused) = Serialization::prune(source, &lint.rules, &drop)?;
    let path = FileRepo::create(source)?;
    Log::wrote(count - unused, unused, &path);
    Ok(())
}
