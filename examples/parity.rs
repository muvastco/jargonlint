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

use jargonlint::{FilePath, Lint, Parsers, Str, StrBuf};

use crate::agreement::{Score, lints, name, proven};

const HELD_OUT: u64 = 5;
const MAX_BYTES: u64 = 1 << 20;

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Corpus {
    repo: Vec<Repo>,
}

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Repo {
    rev: Box<str>,
    url: Box<str>,
}

#[derive(Debug, Default)]
struct Row {
    files: usize,
    held: Score,
    oracle: Duration,
    ours: Duration,
    train: Score,
}

fn cache() -> Option<PathBuf> {
    Some(PathBuf::from(env::var_os("HOME")?).join(".cache/jargonlint-corpus"))
}

fn fetch(root: &Path) -> Option<()> {
    let corpus: Corpus = toml::from_str(include_str!("../tests/corpus.toml")).ok()?;
    fs::create_dir_all(root).ok()?;
    for repo in corpus.repo {
        let name = repo.url.rsplit('/').next()?;
        let dir = root.join(name);
        if dir.exists() {
            continue;
        }
        let status = Command::new("git")
            .args([
                "clone", "--quiet", "--depth", "1", "--branch", &repo.rev, &repo.url,
            ])
            .arg(&dir)
            .status()
            .ok()?;
        if !status.success() {
            return None;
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

fn held_out(relative: &Path) -> bool {
    let mut hasher = DefaultHasher::new();
    relative.hash(&mut hasher);
    hasher.finish().is_multiple_of(HELD_OUT)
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

fn report(rows: &BTreeMap<Str, Row>, lints: &[Lint; 2], only: Option<&str>) -> io::Result<bool> {
    let mut out = io::stdout().lock();
    let own = &lints[0].rules.syntax.parsers;
    let mut clean = true;
    writeln!(
        out,
        "language\town\tfiles\theld words\theld hits\ttrain words\tours ms\toracle ms"
    )?;
    for (language, row) in rows {
        let mine = own.iter().any(|name| name == language);
        if mine && !row.held.passes() {
            clean = false;
        }
        writeln!(
            out,
            "{language}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            if mine { "yes" } else { "no" },
            row.files,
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
        let mut misses: Vec<_> = row.train.misses().iter().collect();
        misses.sort_by_key(|entry| Reverse(entry.1.0));
        for ((word, mine, theirs), (count, at)) in misses.into_iter().take(40) {
            writeln!(
                out,
                "{count}\t{word}\tours {}\toracle {}\t{at}",
                name(*mine),
                name(*theirs)
            )?;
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
    let only = first.as_deref();
    let lints = lints()?;
    let mut found = Vec::new();
    files(&root, &mut found);
    found.sort();
    let mut rows: BTreeMap<Str, Row> = BTreeMap::new();
    for path in found {
        let relative = path.strip_prefix(&root).ok()?;
        let name = path.to_str()?;
        let Some(language) = Parsers::language(&FilePath::from(name), &[], &lints[0].rules.syntax)
        else {
            continue;
        };
        if only.is_some_and(|wanted| wanted != language) {
            continue;
        }
        let Ok(bytes) = fs::read(&path) else {
            continue;
        };
        let Ok(text) = Str::from_utf8(bytes) else {
            continue;
        };
        let row = rows.entry(Str::from(language)).or_default();
        row.files += 1;
        let [ours, oracle] = &lints;
        for (lint, time) in [(ours, &mut row.ours), (oracle, &mut row.oracle)] {
            let start = Instant::now();
            let _spans = lint
                .parsers
                .spans(&FilePath::from(name), &text, &lint.rules.syntax);
            *time += start.elapsed();
        }
        let score = if held_out(relative) {
            &mut row.held
        } else {
            &mut row.train
        };
        score.add([ours, oracle], name, &text, &proven(language)?);
    }
    report(&rows, &lints, only).ok()
}
