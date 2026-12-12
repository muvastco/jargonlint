use core::fmt::Write as _;
use std::fs;
use std::path::Path;

use googletest::prelude::*;
use jargonlint::{Str, StrBuf};
use toml::{Table, Value};

const BIG: &str = "the file is too big: split a table out";
const FILES: &str = "a file type row names the parser of some other file";
const MAIN: &str = "assets/defaults.toml";
const MAX_BYTES: usize = 12_000;
const PLACE: &str = "a table is in the wrong file: the file name is the table path with - for .";
const ROOT: &str = "assets/defaults.toml holds root keys only: move each table to a drop-in file";

fn drop_in_problems(stem: &str, text: &str) -> Result<Vec<&'static str>> {
    let table: Table = toml::from_str(text).or_fail()?;
    let mut problems = size_problems(text);
    let syntax = ["rules", "syntax"]
        .iter()
        .try_fold(&table, |at, key| at.get(*key)?.as_table());
    let named = |key: &str| syntax?.get(key)?.as_table();
    if named("files").is_some_and(|rows| rows.values().any(|value| value.as_str() != Some(stem))) {
        problems.push(FILES);
    }
    let right = named("parsers").map_or_else(
        || {
            stem.split('-')
                .try_fold(&table, |at, part| {
                    at.keys().eq([part]).then(|| at.get(part)?.as_table())?
                })
                .is_some()
        },
        |parsers| parsers.keys().eq([stem]),
    );
    if !right {
        problems.push(PLACE);
    }
    Ok(problems)
}

fn main_problems(text: &str) -> Result<Vec<&'static str>> {
    let table: Table = toml::from_str(text).or_fail()?;
    let mut problems = size_problems(text);
    if table.values().any(Value::is_table) {
        problems.push(ROOT);
    }
    Ok(problems)
}

fn read(path: &Path) -> Result<Str> {
    Str::from_utf8(fs::read(path).or_fail()?).or_fail()
}

fn size_problems(text: &str) -> Vec<&'static str> {
    if text.len() > MAX_BYTES {
        vec![BIG]
    } else {
        Vec::with_capacity(usize::MIN)
    }
}

#[gtest]
fn gate_flags_planted_drop_ins() -> Result<()> {
    let mut big = StrBuf::new();
    write!(big, "[grade]\nwords = \"{:a<MAX_BYTES$}\"\n", "").or_fail()?;
    verify_that!(drop_in_problems("grade", big.as_str())?, eq(&vec![BIG]))?;
    let zork =
        "[rules.syntax.files]\nzk = \"zork\"\n\n[rules.syntax.parsers.zork]\nkeywords = []\n";
    verify_that!(drop_in_problems("zork", zork)?, is_empty())?;
    verify_that!(drop_in_problems("grade", zork)?, eq(&vec![FILES, PLACE]))?;
    let path = "[rules.path]\nkinds = 1\n\n[rules.path.cases]\nkebab = 2\n";
    verify_that!(drop_in_problems("rules-path", path)?, is_empty())?;
    verify_that!(drop_in_problems("rules", path)?, is_empty())?;
    verify_that!(drop_in_problems("path", path)?, eq(&vec![PLACE]))?;
    verify_that!(
        drop_in_problems("rules-path", "[rules.path]\n[rules.prune]\n")?,
        eq(&vec![PLACE])
    )?;
    verify_that!(main_problems("threads = 8\n")?, is_empty())?;
    verify_that!(
        main_problems("threads = 8\n\n[grade]\nmax = 5\n")?,
        eq(&vec![ROOT])
    )
}

#[gtest]
fn each_defaults_file_passes() -> Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join(MAIN);
    verify_that!(main_problems(&read(&root)?)?, is_empty()).failure_message(MAIN)?;
    let mut seen = 0_usize;
    for entry in fs::read_dir(root.with_extension("toml.d")).or_fail()? {
        let path = entry.or_fail()?.path();
        let stem = path.file_stem().and_then(|stem| stem.to_str()).or_fail()?;
        verify_that!(drop_in_problems(stem, &read(&path)?)?, is_empty()).failure_message(stem)?;
        seen += 1;
    }
    verify_that!(seen, gt(0))
}
