use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use googletest::prelude::*;
use jargonlint::StrBuf;

const SCRIPT: &str = "#!/bin/sh\necho \"script $*\"\n";
const TARGETS: [&str; 4] = [
    "aarch64-apple-darwin",
    "aarch64-unknown-linux-musl",
    "x86_64-apple-darwin",
    "x86_64-unknown-linux-musl",
];

#[gtest]
fn bad_sha256_fails_and_keeps_nothing() -> Result<()> {
    let dir = release("plugin_bin_bad_sum", true)?;
    let output = plugin_bin(&dir, &["--version"])?;
    verify_that!(output.status.code(), some(eq(2)))?;
    verify_that!(output.stdout, is_empty())?;
    let kept = fs::read_dir(dir.join("cache"))
        .or_fail()?
        .flat_map(|version| {
            version
                .ok()
                .and_then(|entry| fs::read_dir(entry.path()).ok())
                .into_iter()
                .flatten()
        });
    verify_that!(kept.count(), eq(0))
}

#[gtest]
fn fetch_once_then_use_the_cache() -> Result<()> {
    let dir = release("plugin_bin_fetch", false)?;
    let old = dir.join("cache").join("v0.0.0");
    let kept = dir.join("cache").join("v1.2.3");
    fs::create_dir_all(&old).or_fail()?;
    let first = plugin_bin(&dir, &["--version"])?;
    verify_that!(first.status.code(), some(eq(0)))?;
    verify_that!(
        first.stdout.as_slice(),
        eq(b"script --version\n".as_slice())
    )?;
    verify_that!(old.exists(), eq(false))?;
    verify_that!(kept.exists(), eq(true))?;
    fs::remove_dir_all(dir.join("rel")).or_fail()?;
    let second = plugin_bin(&dir, &["-f", "unix"])?;
    verify_that!(second.status.code(), some(eq(0)))?;
    verify_that!(second.stdout.as_slice(), eq(b"script -f unix\n".as_slice()))
}

fn plugin_bin(dir: &Path, args: &[&str]) -> Result<Output> {
    let mut url = OsString::from("file://");
    url.push(dir.join("rel"));
    Command::new(dir.join("bin").join("jargonlint"))
        .args(args)
        .env("CLAUDE_PLUGIN_DATA", dir.join("cache"))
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
    let plugin = dir.join("bin");
    fs::create_dir_all(&pkg).or_fail()?;
    fs::create_dir_all(&rel).or_fail()?;
    fs::create_dir_all(&plugin).or_fail()?;
    let _bytes: u64 = fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("plugin/bin/jargonlint"),
        plugin.join("jargonlint"),
    )
    .or_fail()?;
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
    fs::write(plugin.join("pinned.txt"), pinned).or_fail()?;
    Ok(dir)
}
