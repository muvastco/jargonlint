use core::fmt::Write as _;
use core::ops::{Div, Mul};
use std::collections::BTreeMap;
use std::env;
use std::fs::{self, File};
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use inferno::flamegraph::{self, Options};
use jargonlint::{LintCli, LintController, Str, StrBuf};
use pprof::ProfilerGuard;

const CHILD: &str = "JARGONLINT_PROFILE_CHILD";
const HERTZ: i32 = 1999;
const RUNS: &str = "JARGONLINT_PROFILE_RUNS";
const RUNS_DEFAULT: usize = 200;
const TOP: usize = 40;
const WIDTH: usize = 140;

fn child(out: &Path) -> Option<()> {
    let guard = ProfilerGuard::new(HERTZ).ok()?;
    let _response = LintController::lint(LintCli::request());
    let report = guard.report().build().ok()?;
    let mut lines = StrBuf::new();
    let counts: BTreeMap<Str, isize> = report
        .data
        .iter()
        .map(|(frames, count)| {
            let mut line = StrBuf::new();
            for frame in frames.frames.iter().rev() {
                for symbol in frame.iter().rev() {
                    if !line.as_str().is_empty() {
                        line.push_str(";");
                    }
                    line.push_str(&symbol.name());
                }
            }
            (Str::from(line.as_str()), *count)
        })
        .collect();
    for (line, count) in counts {
        writeln!(lines.0, "{line} {count}").ok()?;
    }
    fs::write(out, lines.0).ok()
}

fn main() -> ExitCode {
    let done = env::var_os(CHILD).map_or_else(parent, |out| child(Path::new(&out)));
    if done.is_some() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn parent() -> Option<()> {
    let runs = match env::var(RUNS) {
        Ok(runs) => runs.parse().ok()?,
        Err(_error) => RUNS_DEFAULT,
    };
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/profile");
    fs::create_dir_all(&dir).ok()?;
    let out = dir.join("child.folded");
    let me = env::current_exe().ok()?;
    let mut counts: BTreeMap<Str, usize> = BTreeMap::new();
    for _run in 0..runs {
        let status = Command::new(&me)
            .args(env::args_os().skip(1))
            .env(CHILD, &out)
            .stdout(File::create(dir.join("stdout.txt")).ok()?)
            .status()
            .ok()?;
        let _code: i32 = status.code()?;
        let text = Str::from_utf8(fs::read(&out).ok()?).ok()?;
        for line in text.lines() {
            let (call, count) = line.rsplit_once(' ')?;
            *counts.entry(Str::from(call)).or_default() += count.parse::<usize>().ok()?;
        }
    }
    let mut folded = StrBuf::new();
    for (call, count) in &counts {
        writeln!(folded.0, "{call} {count}").ok()?;
    }
    fs::write(dir.join("folded.txt"), folded.as_str()).ok()?;
    let svg = File::create(dir.join("flamegraph.svg")).ok()?;
    flamegraph::from_lines(&mut Options::default(), folded.as_str().lines(), svg).ok()?;
    tables(&counts, &dir)
}

fn percent(count: usize, total: usize) -> Option<f64> {
    let count = f64::from(u32::try_from(count).ok()?);
    let total = f64::from(u32::try_from(total.max(1)).ok()?);
    Some(Div::div(Mul::mul(count, 100.0), total))
}

fn short(frame: &str) -> &str {
    let name = frame.rsplit_once("::h").map_or(frame, |(name, _hash)| name);
    let name = name.strip_suffix("::{{closure}}").map_or(name, |name| name);
    name.char_indices()
        .nth(WIDTH)
        .map_or(name, |(at, _letter)| name.get(..at).map_or(name, |cut| cut))
}

fn tables(counts: &BTreeMap<Str, usize>, dir: &Path) -> Option<()> {
    let total: usize = counts.values().sum();
    let mut own: BTreeMap<&str, usize> = BTreeMap::new();
    let mut inside: BTreeMap<&str, usize> = BTreeMap::new();
    for (call, count) in counts {
        let frames: Vec<&str> = call.split(';').map(short).collect();
        if let Some(leaf) = frames.last() {
            *own.entry(leaf).or_default() += count;
        }
        let mut seen: Vec<&str> = Vec::with_capacity(frames.len());
        for frame in frames {
            if !seen.contains(&frame) {
                seen.push(frame);
                *inside.entry(frame).or_default() += count;
            }
        }
    }
    let ours: BTreeMap<&str, usize> = inside
        .iter()
        .filter(|(name, _count)| name.contains("jargonlint::"))
        .map(|(name, count)| (*name, *count))
        .collect();
    let mut text = StrBuf::new();
    writeln!(text.0, "total {total}").ok()?;
    for (title, table) in [
        ("self", &own),
        ("total", &inside),
        ("jargonlint total", &ours),
    ] {
        let mut rows: Vec<(&&str, &usize)> = table.iter().collect();
        rows.sort_by(|left, right| right.1.cmp(left.1));
        writeln!(text.0, "\n{title}").ok()?;
        for (name, count) in rows.into_iter().take(TOP) {
            writeln!(text.0, "{:5.1}%  {name}", percent(*count, total)?).ok()?;
        }
    }
    fs::write(dir.join("tables.txt"), text.as_str()).ok()?;
    io::stderr().write_all(text.as_str().as_bytes()).ok()
}
