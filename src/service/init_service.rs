use crate::domain::{ReadingLevel, Tally};
use crate::model::{AppError, Config, InitRequest, Input, LintResponse, PruneFilter, RunError};
use crate::repo::{ConsoleRepo, FileRepo, PosRepo, SettingsRepo, WordRepo, WordTreeRepo};
use crate::service::lint_service::{build, walk};
use crate::service::term_service;
use crate::shared::{Deserialization, FilePath, PickTree, Serialization, Set, Str, StrBuf};

#[derive(Debug)]
pub struct InitService;

impl InitService {
    pub(crate) fn init(request: InitRequest) -> LintResponse {
        let defaults = match SettingsRepo::config() {
            Ok(defaults) => defaults,
            Err(error) => {
                ConsoleRepo::failed(error);
                return LintResponse::Broken;
            }
        };
        match run(request, &defaults) {
            Ok(()) => LintResponse::Clean,
            Err(error) => {
                ConsoleRepo::failed(error);
                LintResponse::Failed(defaults.output.exit_failed)
            }
        }
    }
}

fn presets(config: &Config) -> AppError<(Vec<Str>, Vec<Str>)> {
    let files = &config.files;
    let exclude = PickTree::new(files, &[], &config.skip.paths)?;
    let every = PickTree::new(files, &files.every, &[])?;
    let roots = FileRepo::roots(&files.paths)?;
    let found = FileRepo::walk(
        exclude,
        &[every],
        (files, &config.skip, config.threads),
        &roots,
    )?;
    let mut sets: Vec<_> = config
        .path
        .preset
        .iter()
        .filter(|(name, _set)| !files.init_presets_skip.contains(name))
        .collect();
    sets.sort_by(|left, right| left.0.cmp(right.0));
    let mut presets = Vec::with_capacity(usize::MIN);
    let mut globs = Vec::with_capacity(usize::MIN);
    let dot = config.path.dot.as_ref();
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

fn run(request: InitRequest, defaults: &Config) -> AppError<()> {
    let target = match request.config {
        Some(path) => FilePath(FileRepo::move_into_config(path)?.0),
        None => FilePath::from(defaults.files.config.as_ref()),
    };
    let (source, count) =
        Serialization::init(target, defaults, SettingsRepo::defaults(), WordRepo::base())?;
    let (mut config, mut source) =
        Deserialization::layered(SettingsRepo::defaults(), &defaults.files, source)?;
    let (presets, globs) = presets(&config)?;
    if !presets.is_empty() {
        let found = Serialization::path(source, defaults, &presets, &globs)?;
        (config, source) =
            Deserialization::layered(SettingsRepo::defaults(), &defaults.files, found)?;
    }
    let input = Input {
        config: None,
        ignore_patterns: Vec::with_capacity(usize::MIN),
        paths: Vec::with_capacity(usize::MIN),
        stdin: false,
        stdin_filename: None,
    };
    let paths = walk(input, &config)?;
    let (bom, binary) = (config.files.byte_order_mark, config.files.binary_bytes);
    let lint = build(config)?;
    let mut tally = Tally::new(&lint.words);
    let mut skipped = Vec::with_capacity(usize::MIN);
    let mut sources = Vec::with_capacity(usize::MIN);
    for path in paths {
        match FileRepo::read_text(path, bom, binary) {
            Ok(Some(text)) => {
                lint.tally(&text.text, &mut tally);
                sources.push(text);
            }
            Ok(None) => {}
            Err(RunError::Read {
                path,
                source: _source,
            }) => {
                ConsoleRepo::skipped(&path);
                skipped.push(path);
            }
            Err(RunError::Encoding { path } | RunError::Utf16 { path }) => {
                ConsoleRepo::skipped(&path);
                skipped.push(path);
            }
            Err(error) => return Err(error),
        }
    }
    let source = if skipped.is_empty() {
        source
    } else {
        Serialization::skip(source, &lint.config, &skipped)?
    };
    let none = Tally::new(&lint.words);
    let drop = tally.matching(
        &PruneFilter::default(),
        (&none, &none),
        &lint.config.prune,
        |word| ReadingLevel::syllables(word, lint.dictionary, &lint.config.syllables),
    );
    let (source, unused) = Serialization::prune(source, &lint.config, &drop)?;
    let found = term_service::tally(&lint, &sources)?;
    let broken: Vec<Str> = found
        .breaks
        .iter()
        .chain(&found.docs)
        .flat_map(|term| {
            [
                Str::from(term.field.as_ref()),
                Str::from(term.lead.as_ref()),
            ]
        })
        .collect();
    let all =
        lint.lookup(WordTreeRepo::tree())
            .list(found, &Set::default(), PosRepo::parts_of_speech());
    let mut terms = Set::new();
    for (word, _uses) in &all.consistent {
        if !broken.contains(word) {
            let _new: bool = terms.0.insert(word.as_ref());
        }
    }
    let (source, moved) = Serialization::terms(source, &lint.config, &terms)?;
    let path = FileRepo::create(source)?;
    ConsoleRepo::wrote(count - unused, moved, unused, &path);
    Ok(())
}
