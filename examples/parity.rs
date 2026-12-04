#[path = "../tests/agreement/mod.rs"]
pub mod agreement;

use core::cmp::Reverse;
use core::fmt::Write as _;
use core::hash::{Hash as _, Hasher as _};
use core::time::Duration;
use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::hash::DefaultHasher;
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::time::Instant;

use jargonlint::{ArboriumParser, FilePath, Lint, Parsers, Str, StrBuf};

use crate::agreement::{Score, fluent_spans, lints, name, proven};

const CRASHES: [&str; 2] = ["php", "tlaplus"];
const FLUENT: &str = "fluent";
const HELD_OUT: u64 = 5;
const MAX_BYTES: u64 = 1 << 20;
const MAX_FILES: usize = 2000;

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Corpus {
    names: BTreeMap<Box<str>, Box<str>>,
    repo: Vec<Repo>,
}

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Repo {
    #[serde(default)]
    names: BTreeMap<Box<str>, Box<str>>,
    rev: Box<str>,
    url: Box<str>,
}

impl Repo {
    fn detect(
        &self,
        relative: &Path,
        name: &str,
        names: &BTreeMap<Box<str>, Box<str>>,
    ) -> Option<Str> {
        let mut glob = StrBuf::new();
        if let Some(extension) = relative
            .extension()
            .and_then(|extension| extension.to_str())
        {
            let _written = write!(glob, "*.{extension}");
        }
        let glob = glob.take();
        let extension = relative
            .components()
            .filter_map(|part| part.as_os_str().to_str())
            .chain([glob.as_ref()])
            .find_map(|part| self.names.get(part).or_else(|| names.get(part)))?;
        let mut out = StrBuf::new();
        let _written = write!(out, "{name}.{extension}");
        Some(out.take())
    }

    fn dir(&self) -> Option<Str> {
        let mut parts = self.url.rsplit('/');
        let name = parts.next()?;
        let owner = parts.next()?;
        let mut out = StrBuf::new();
        let _written = write!(out, "{owner}-{name}");
        Some(out.take())
    }
}

#[derive(Debug, Default)]
struct Row {
    files: usize,
    held: Score,
    oracle: Duration,
    ours: Duration,
    skipped: usize,
    train: Score,
}

fn cache() -> Option<PathBuf> {
    Some(PathBuf::from(env::var_os("HOME")?).join(".cache/jargonlint-corpus"))
}

fn corpus() -> Option<Corpus> {
    toml::from_str::<Corpus>(include_str!("../tests/corpus.toml")).ok()
}

fn fetch(root: &Path) -> Option<()> {
    for repo in corpus()?.repo {
        let dir = root.join(repo.dir()?.as_ref());
        if dir.join(".git").exists() {
            continue;
        }
        fs::create_dir_all(&dir).ok()?;
        let steps: [&[&str]; 4] = [
            &["init", "--quiet"],
            &["remote", "add", "origin", &repo.url],
            &["fetch", "--quiet", "--depth", "1", "origin", &repo.rev],
            &["checkout", "--quiet", "FETCH_HEAD"],
        ];
        for step in steps {
            let status = Command::new("git")
                .arg("-C")
                .arg(&dir)
                .args(step)
                .status()
                .ok()?;
            if !status.success() {
                return None;
            }
        }
    }
    Some(())
}

fn files(dir: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        match (kind.is_dir(), entry.file_name() == ".git") {
            (true, false) => files(&path, found),
            (true, true) => {}
            (false, _) => {
                if entry.metadata().is_ok_and(|meta| meta.len() <= MAX_BYTES) {
                    found.push(path);
                }
            }
        }
    }
}

fn main() -> ExitCode {
    match run() {
        Some(true) => ExitCode::SUCCESS,
        Some(false) | None => ExitCode::FAILURE,
    }
}

fn percent(hundredths: Option<usize>) -> Str {
    let mut out = StrBuf::new();
    let _written = match hundredths {
        Some(value) => write!(
            out,
            "{}.{:02}",
            value.div_euclid(100),
            value.rem_euclid(100)
        ),
        None => out.write_str("-"),
    };
    out.take()
}

fn probe(name: &str, shown: &str, language: &str) -> Option<bool> {
    let text = Str::from_utf8(fs::read(name).ok()?).ok()?;
    let lints = lints()?;
    if ArboriumParser::for_language(language)?.clean(&text)? {
        let _spans = lints[1]
            .parsers
            .spans(&FilePath::from(shown), &text, &lints[1].rules.syntax);
    }
    Some(true)
}

fn report(rows: &BTreeMap<Str, Row>, lints: &[Lint; 2], only: Option<&str>) -> io::Result<bool> {
    let mut out = io::stdout().lock();
    let own = &lints[0].rules.syntax.parsers;
    let mut clean = true;
    writeln!(
        out,
        "language\town\tfiles\tskipped\theld words\theld hits\ttrain words\tours ms\toracle ms"
    )?;
    for (language, row) in rows {
        let mine = own.iter().any(|name| name == language);
        if mine && !row.held.passes() {
            clean = false;
        }
        writeln!(
            out,
            "{language}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            if mine { "yes" } else { "no" },
            row.files,
            row.skipped,
            percent(row.held.word_hundredths()),
            percent(row.held.hit_hundredths()),
            percent(row.train.word_hundredths()),
            row.ours.as_millis(),
            row.oracle.as_millis(),
        )?;
    }
    if let Some(language) = only
        && let Some(row) = rows.get(language)
    {
        for (label, score) in [("held", &row.held), ("train", &row.train)] {
            let mut misses: Vec<_> = score.misses().iter().collect();
            misses.sort_by_key(|entry| Reverse(entry.1.0));
            for ((word, mine, theirs), (count, at)) in misses.into_iter().take(30) {
                writeln!(
                    out,
                    "{label}\t{count}\t{word}\tours {}\toracle {}\t{at}",
                    name(*mine),
                    name(*theirs)
                )?;
            }
        }
    }
    Ok(clean)
}

fn run() -> Option<bool> {
    let root = cache()?;
    let mut args = env::args().skip(1);
    let first = args.next();
    if first.as_deref() == Some("fetch") {
        return fetch(&root).map(|()| true);
    }
    if first.as_deref() == Some("probe") {
        return probe(&args.next()?, &args.next()?, &args.next()?);
    }
    let only = first.as_deref();
    let lints = lints()?;
    let mut found = Vec::new();
    let corpus = corpus()?;
    for repo in corpus.repo {
        let dir = root.join(repo.dir()?.as_ref());
        let mut paths = Vec::new();
        files(&dir, &mut paths);
        for path in paths {
            let relative = path.strip_prefix(&dir).ok()?;
            let name = Str::from(path.to_str()?);
            let detect = repo.detect(relative, &name, &corpus.names);
            let mut hasher = DefaultHasher::new();
            relative.hash(&mut hasher);
            found.push((hasher.finish(), name, detect));
        }
    }
    found.sort();
    let mut rows: BTreeMap<Str, Row> = BTreeMap::new();
    for (hash, name, detect) in found {
        let shown = detect.as_ref().map_or(&name, |path| path);
        let Some(language) =
            Parsers::language(&FilePath::from(shown.as_ref()), &[], &lints[0].rules.syntax)
        else {
            continue;
        };
        if only.is_some_and(|wanted| wanted != language) {
            continue;
        }
        let row = rows.entry(Str::from(language)).or_default();
        if row.files >= MAX_FILES {
            continue;
        }
        let Ok(bytes) = fs::read(name.as_ref()) else {
            continue;
        };
        let Ok(text) = Str::from_utf8(bytes) else {
            continue;
        };
        if CRASHES.contains(&language) && !survives(&name, shown, language)? {
            row.skipped += 1;
            continue;
        }
        let ast = language == FLUENT;
        if !ast && !ArboriumParser::for_language(language)?.clean(&text)? {
            row.skipped += 1;
            continue;
        }
        row.files += 1;
        let [ours, oracle] = &lints;
        let path = FilePath::from(shown.as_ref());
        let ours_start = Instant::now();
        let _spans = ours.parsers.spans(&path, &text, &ours.rules.syntax);
        row.ours += ours_start.elapsed();
        let start = Instant::now();
        let theirs = if ast {
            fluent_spans(&text)
        } else {
            oracle.parsers.spans(&path, &text, &oracle.rules.syntax)
        };
        row.oracle += start.elapsed();
        let score = if hash.is_multiple_of(HELD_OUT) {
            &mut row.held
        } else {
            &mut row.train
        };
        if ast {
            score.add_spans(ours, shown, &text, &theirs);
        } else {
            score.add([ours, oracle], shown, &text, &proven(language)?);
        }
    }
    report(&rows, &lints, only).ok()
}

fn survives(name: &str, shown: &str, language: &str) -> Option<bool> {
    Some(
        Command::new(env::current_exe().ok()?)
            .args(["probe", name, shown, language])
            .status()
            .ok()?
            .success(),
    )
}
