use std::env;
use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use googletest::prelude::*;
use jargonlint::Str;

fn input(dir: &Path) -> Result<PathBuf> {
    fs::read_dir(dir)
        .or_fail()?
        .filter_map(|entry| entry.ok().map(|found| found.path()))
        .find(|path| path.file_stem().is_some_and(|stem| stem == "input"))
        .or_fail()
}

fn strip(dir: &Path, input: &Path) -> Result<Str> {
    let mut child = Command::new(env!("CARGO_BIN_EXE_jargonlint"))
        .arg("strip")
        .arg("--config")
        .arg(dir.join("config.toml"))
        .arg("--stdin")
        .arg("--stdin-filename")
        .arg(input.file_name().or_fail()?)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .or_fail()?;
    child
        .stdin
        .take()
        .or_fail()?
        .write_all(&fs::read(input).or_fail()?)
        .or_fail()?;
    let output = child.wait_with_output().or_fail()?;
    verify_that!(output.status.code(), some(any![eq(0_i32), eq(1_i32)]))?;
    Str::from_utf8(output.stdout).or_fail()
}

#[gtest]
fn each_case_cuts_to_its_expected_text() -> Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/strip");
    let mut cases: Vec<PathBuf> = fs::read_dir(&root)
        .or_fail()?
        .filter_map(|entry| entry.ok().map(|found| found.path()))
        .collect();
    cases.sort();
    verify_that!(cases, not(is_empty()))?;
    for dir in &cases {
        let input = input(dir)?;
        let got = strip(dir, &input)?;
        let golden = dir
            .join("expected")
            .with_extension(input.extension().or_fail()?);
        if env::var_os("JARGONLINT_UPDATE_SNAPSHOTS").is_some() {
            fs::write(&golden, got.as_ref()).or_fail()?;
        }
        let want = Str::from_utf8(fs::read(&golden).or_fail()?).or_fail()?;
        verify_that!(
            (dir.as_path(), got.as_ref()),
            eq((dir.as_path(), want.as_ref()))
        )?;
    }
    Ok(())
}
