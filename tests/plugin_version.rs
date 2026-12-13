use std::fs;
use std::path::Path;
use std::process::Command;

use googletest::prelude::*;
use jargonlint::Str;
use regex::Regex;

fn read(path: &str) -> Result<Str> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    Str::from_utf8(fs::read(root.join(path)).or_fail()?).or_fail()
}

#[gtest]
fn plugin_files_match_the_crate() -> Result<()> {
    let version = Regex::new(r#""version": "([^"]*)""#).or_fail()?;
    for path in ["plugin/plugin.json", ".claude-plugin/marketplace.json"] {
        let text = read(path)?;
        let got = version
            .captures(&text)
            .and_then(|found| found.get(1))
            .map(|found| found.as_str());
        verify_that!(got, some(eq(env!("CARGO_PKG_VERSION")))).failure_message(path)?;
    }
    verify_that!(
        read("plugin/.claude-plugin/plugin.json")?,
        eq(&read("plugin/plugin.json")?)
    )
    .failure_message("plugin/.claude-plugin/plugin.json must match plugin/plugin.json")?;
    verify_that!(read("plugin/LICENSE")?, eq(&read("LICENSE")?))
        .failure_message("plugin/LICENSE must match LICENSE")
}

#[gtest]
fn plugin_holds_no_scripts() -> Result<()> {
    let listed = Command::new("git")
        .args(["ls-files", "-z", "plugin"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .or_fail()?;
    verify_that!(listed.status.success(), eq(true))?;
    let odd: Vec<&str> = str::from_utf8(&listed.stdout)
        .or_fail()?
        .split('\0')
        .filter(|path| !path.is_empty() && *path != "plugin/LICENSE")
        .filter(|path| {
            ![".md", ".json", ".png"]
                .iter()
                .any(|end| path.ends_with(end))
        })
        .collect();
    verify_that!(odd, is_empty()).failure_message(
        "the Claude plugin list takes only Markdown, JSON and PNG files in plugin/",
    )
}

#[gtest]
fn plugin_text_has_no_links_or_install_steps() -> Result<()> {
    let listed = Command::new("git")
        .args(["ls-files", "-z", "plugin/*.md"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .or_fail()?;
    verify_that!(listed.status.success(), eq(true))?;
    let link =
        Regex::new(r"://|www\.|curl|install|download|cargo|\.(com|org|net|io|dev)\b").or_fail()?;
    for path in str::from_utf8(&listed.stdout)
        .or_fail()?
        .split('\0')
        .filter(|path| !path.is_empty())
    {
        let text = read(path)?;
        let found = link.find(&text).map(|hit| hit.as_str());
        verify_that!((path, found), eq((path, None))).failure_message(
            "the Claude plugin list takes no link and no step to get the tool in plugin/ text",
        )?;
    }
    let manifest = read("plugin/plugin.json")?;
    for key in ["\"repository\"", "\"$schema\""] {
        verify_that!((key, manifest.contains(key)), eq((key, false)))
            .failure_message("the Claude plugin list takes a link only in homepage and url")?;
    }
    Ok(())
}
