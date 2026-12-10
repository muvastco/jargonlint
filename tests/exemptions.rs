use core::fmt::Write as _;
use core::str;
use std::fs;
use std::path::Path;
use std::process::Command;

use googletest::prelude::*;
use jargonlint::{Str, StrBuf};
use regex::Regex;

type Applies = fn(&str, bool) -> bool;

struct Rule {
    applies: Applies,
    pattern: Regex,
}

struct Rules {
    each: Vec<Rule>,
    shebang: Regex,
}

fn has_extension(path: &str, want: &str) -> bool {
    Path::new(path).extension().is_some_and(|ext| ext == want)
}

fn hits(rules: &Rules, path: &str, text: &str) -> Result<Vec<Str>> {
    let shell = has_extension(path, "sh")
        || text
            .lines()
            .next()
            .is_some_and(|first| rules.shebang.is_match(first));
    let mut found = Vec::with_capacity(usize::MIN);
    for rule in rules.each.iter().filter(|rule| (rule.applies)(path, shell)) {
        for (at, line) in text.lines().enumerate() {
            if rule.pattern.is_match(line) {
                let mut out = StrBuf::new();
                write!(out, "{path}:{}: {line}", at + 1).or_fail()?;
                found.push(out.take());
            }
        }
    }
    Ok(found)
}

fn rules() -> Result<Rules> {
    let table: [(&str, Applies); 5] = [
        (
            r"#!?\[(cfg_attr\(.*)?(expect|allow|warn)\(|#!?\[(cfg_attr\(.*)?must_use",
            |path, _shell| has_extension(path, "rs"),
        ),
        (
            "(^|[[:space:]])# *shellcheck +(.* )?(disable=|source=/dev/null)",
            |path, shell| shell || path == "justfile" || path.starts_with(".github/workflows/"),
        ),
        ("zizmor: *ignore", |path, _shell| {
            path.starts_with(".github/workflows/")
        }),
        (
            "(stylelint|html-validate|markuplint)-disable|prettier-ignore",
            |path, _shell| path.starts_with("site/"),
        ),
        ("tflint-ignore", |path, _shell| path.starts_with("infra/")),
    ];
    let mut each = Vec::with_capacity(table.len());
    for (pattern, applies) in table {
        each.push(Rule {
            applies,
            pattern: Regex::new(pattern).or_fail()?,
        });
    }
    Ok(Rules {
        each,
        shebang: Regex::new("^#!.*[/[:space:]](ba)?sh([[:space:]]|$)").or_fail()?,
    })
}

#[gtest]
fn gate_flags_planted_exemptions() -> Result<()> {
    let rules = rules()?;
    let mut rust = StrBuf::new();
    let (allow, must_use, disable) = ("allow", "must_use", "disable");
    write!(
        rust,
        "#[{allow}(dead_code)]\nfn kept() {{}}\n#![{must_use}]"
    )
    .or_fail()?;
    let mut shell = StrBuf::new();
    write!(shell, "#!/bin/sh\n# shellcheck {disable}=SC2086\n").or_fail()?;
    let (rust, shell) = (rust.take(), shell.take());
    let mut lines = hits(&rules, "src/planted.rs", &rust)?;
    lines.extend(hits(&rules, "plugin/bin/planted", &shell)?);
    lines.extend(hits(&rules, "docs/kept.md", &rust)?);
    let lines = lines.iter().map(Str::as_ref).collect::<Vec<&str>>();
    verify_that!(
        lines,
        elements_are![
            starts_with("src/planted.rs:1:"),
            starts_with("src/planted.rs:3:"),
            starts_with("plugin/bin/planted:2:"),
        ]
    )
}

#[gtest]
fn no_inline_lint_exemptions() -> Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let listed = Command::new("git")
        .args(["ls-files", "-z"])
        .current_dir(root)
        .output()
        .or_fail()?;
    verify_that!(listed.status.success(), eq(true))?;
    let rules = rules()?;
    let mut found = Vec::with_capacity(usize::MIN);
    for path in str::from_utf8(&listed.stdout)
        .or_fail()?
        .split('\0')
        .filter(|path| !path.is_empty())
    {
        let Ok(bytes) = fs::read(root.join(path)) else {
            continue;
        };
        if let Ok(text) = str::from_utf8(&bytes) {
            found.extend(hits(&rules, path, text)?);
        }
    }
    verify_that!(found, is_empty()).failure_message(
        "fix the code above, or set the lint off in Cargo.toml [lints] or .shellcheckrc or the site or infra/.tflint.hcl lint config",
    )
}
