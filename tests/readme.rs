use core::fmt::Write as _;

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::path::Path;

use googletest::prelude::*;
use jargonlint::{SettingsRepo, Str, StrBuf};
use regex::Regex;

const HEADING: &str = "\n## File types\n";

fn expected(readme: &str) -> Result<StrBuf> {
    let rules = SettingsRepo::rules().or_fail()?;
    let mut ends: BTreeMap<&str, BTreeSet<&str>> = SettingsRepo::parsers()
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
            .insert(end.as_ref());
    }
    let (intro, _table) = readme.split_once(HEADING).or_fail()?;
    let mut count = StrBuf::new();
    write!(count, "It has {} parsers", ends.len()).or_fail()?;
    let counted = Regex::new(r"It has \d+ parsers").or_fail()?;
    let _found = counted.find(intro).or_fail()?;
    let intro = counted.replace(intro, count.as_str());
    let mut out = StrBuf::new();
    writeln!(
        out,
        "{intro}{HEADING}\nEach parser and its file ends.\n\n| Parser | File ends |\n| --- | --- |"
    )
    .or_fail()?;
    for (parser, found) in &ends {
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
fn readme_lists_each_parser_and_its_file_ends() -> Result<()> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("README.md");
    let readme = Str::from_utf8(fs::read(&path).or_fail()?).or_fail()?;
    let want = expected(&readme)?;
    if env::var_os("JARGONLINT_BLESS").is_some() {
        fs::write(&path, want.as_str()).or_fail()?;
    }
    let got = Str::from_utf8(fs::read(&path).or_fail()?).or_fail()?;
    verify_that!(got.as_ref(), eq(want.as_str()))
}
