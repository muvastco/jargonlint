use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use googletest::prelude::*;
use jargonlint::StrBuf;

const SCRIPT: &str = "#!/bin/sh\necho \"jargonlint 1.2.3\"\n";
const TARGETS: [&str; 4] = [
    "aarch64-apple-darwin",
    "aarch64-unknown-linux-musl",
    "x86_64-apple-darwin",
    "x86_64-unknown-linux-musl",
];

#[gtest]
fn bad_sha256_fails_and_keeps_nothing() -> Result<()> {
    let dir = release("install_bad_sum", true)?;
    let output = install(&dir)?;
    verify_that!(output.status.code(), some(eq(2)))?;
    verify_that!(output.stdout, is_empty())?;
    verify_that!(fs::read_dir(dir.join("bin")).or_fail()?.count(), eq(0))
}

#[gtest]
fn a_windows_path_passes_the_sha256_check() -> Result<()> {
    let dir = release("install\\x", false)?;
    verify_that!(install(&dir)?.status.code(), some(eq(0)))
}

#[gtest]
fn install_once_then_fetch_no_build() -> Result<()> {
    let dir = release("install_fetch", false)?;
    let tool = dir.join("bin").join("jargonlint");
    let first = install(&dir)?;
    verify_that!(first.status.code(), some(eq(0)))?;
    verify_that!(fs::read(&tool).or_fail()?, eq(SCRIPT.as_bytes()))?;
    verify_that!(fs::read_dir(dir.join("bin")).or_fail()?.count(), eq(1))?;
    for build in fs::read_dir(dir.join("rel")).or_fail()? {
        fs::remove_file(build.or_fail()?.path()).or_fail()?;
    }
    let second = install(&dir)?;
    verify_that!(second.status.code(), some(eq(0)))?;
    verify_that!(fs::read(&tool).or_fail()?, eq(SCRIPT.as_bytes()))
}

fn install(dir: &Path) -> Result<Output> {
    let mut url = OsString::from("file://");
    url.push(dir.join("rel"));
    let mut pinned = OsString::from("file://");
    pinned.push(dir.join("pinned.txt"));
    Command::new(Path::new(env!("CARGO_MANIFEST_DIR")).join("site/public/install.sh"))
        .env("JARGONLINT_INSTALL_DIR", dir.join("bin"))
        .env("JARGONLINT_PIN_URL", pinned)
        .env("JARGONLINT_RELEASE_URL", url)
        .output()
        .or_fail()
}

fn release(case: &str, bad_sum: bool) -> Result<PathBuf> {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(case);
    if dir.exists() {
        fs::remove_dir_all(&dir).or_fail()?;
    }
    let pkg = dir.join("pkg");
    let rel = dir.join("rel");
    fs::create_dir_all(&pkg).or_fail()?;
    fs::create_dir_all(&rel).or_fail()?;
    let mut pinned = b"1.2.3\n".to_vec();
    let bin = pkg.join("jargonlint");
    fs::write(&bin, SCRIPT).or_fail()?;
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).or_fail()?;
    for target in TARGETS {
        let mut name = StrBuf::new();
        name.push_str("jargonlint-");
        name.push_str(target);
        name.push_str(".tar.gz");
        let status = Command::new("tar")
            .arg("-czf")
            .arg(rel.join(name.as_str()))
            .arg("-C")
            .arg(&pkg)
            .arg("jargonlint")
            .status()
            .or_fail()?;
        verify_that!(status.success(), eq(true))?;
        let sum = Command::new("sh")
            .arg("-c")
            .arg(r#"sha256sum "$1" 2>/dev/null || shasum -a 256 "$1""#)
            .arg("sum")
            .arg(name.as_str())
            .current_dir(&rel)
            .output()
            .or_fail()?
            .stdout;
        if bad_sum {
            pinned.extend(b"0000  ");
            pinned.extend(name.as_str().as_bytes());
            pinned.push(b'\n');
        } else {
            pinned.extend(sum);
        }
    }
    fs::write(dir.join("pinned.txt"), pinned).or_fail()?;
    Ok(dir)
}
