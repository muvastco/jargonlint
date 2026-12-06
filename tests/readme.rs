use core::fmt::Write as _;

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use googletest::prelude::*;
use jargonlint::{SettingsRepo, Str, StrBuf};
use regex::Regex;

fn check(path: &Path, want: &StrBuf) -> Result<()> {
    if env::var_os("JARGONLINT_BLESS").is_some() {
        fs::write(path, want.as_str()).or_fail()?;
    }
    verify_that!(read(path)?.as_ref(), eq(want.as_str()))
}

fn ends() -> Result<BTreeMap<&'static str, BTreeSet<Str>>> {
    let rules = SettingsRepo::rules().or_fail()?;
    let mut ends: BTreeMap<&str, BTreeSet<Str>> = SettingsRepo::parsers()
        .iter()
        .map(|&(name, _text)| (name, BTreeSet::new()))
        .collect();
    let sniffed = rules
        .syntax
        .sniff
        .iter()
        .flat_map(|(end, picks)| picks.iter().map(move |(_pattern, parser)| (end, parser)));
    for (end, parser) in rules.syntax.files.iter().chain(sniffed) {
        let _added = ends
            .get_mut(parser.as_ref())
            .or_fail()?
            .insert(Str::from(end.as_ref()));
    }
    Ok(ends)
}

fn path(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(name)
}

fn read(path: &Path) -> Result<Str> {
    Str::from_utf8(fs::read(path).or_fail()?).or_fail()
}

fn readme(text: &str, count: usize) -> Result<StrBuf> {
    let mut line = StrBuf::new();
    write!(line, "It has {count} parsers").or_fail()?;
    let counted = Regex::new(r"It has \d+ parsers").or_fail()?;
    let _found = counted.find(text).or_fail()?;
    let mut out = StrBuf::new();
    out.push_str(&counted.replace(text, line.as_str()));
    Ok(out)
}

fn table(ends: &BTreeMap<&str, BTreeSet<Str>>) -> Result<StrBuf> {
    let mut out = StrBuf::new();
    writeln!(
        out,
        "# File types\n\nEach parser and its file ends.\n\n| Parser | File ends |\n| --- | --- |"
    )
    .or_fail()?;
    for (parser, found) in ends {
        write!(out, "| `{parser}` |").or_fail()?;
        let mut list = found.iter();
        if let Some(first) = list.next() {
            write!(out, " `{first}").or_fail()?;
            for end in list {
                write!(out, " {end}").or_fail()?;
            }
            write!(out, "`").or_fail()?;
        }
        writeln!(out, " |").or_fail()?;
    }
    Ok(out)
}

#[gtest]
fn readme_counts_the_parsers() -> Result<()> {
    let found = ends()?;
    let file = path("README.md");
    let want = readme(&read(&file)?, found.len())?;
    check(&file, &want)
}

#[gtest]
fn supported_file_types_lists_each_parser_and_its_file_ends() -> Result<()> {
    check(&path("SUPPORTED_FILE_TYPES.md"), &table(&ends()?)?)
}
