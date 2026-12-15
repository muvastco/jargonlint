use std::fs;
use std::io::Write as _;
use std::path::Path;
use std::process::{Command, Stdio};

use googletest::prelude::*;
use jargonlint::Str;
use regex::Regex;

fn hook(command: &str, dir: &Path, input: &str) -> Result<(Option<i32>, Str)> {
    let mut child = Command::new("sh")
        .args(["-c", command])
        .current_dir(dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .or_fail()?;
    child
        .stdin
        .take()
        .or_fail()?
        .write_all(input.as_bytes())
        .or_fail()?;
    let output = child.wait_with_output().or_fail()?;
    Ok((
        output.status.code(),
        Str::from_utf8(output.stdout).or_fail()?,
    ))
}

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

#[gtest]
fn plugin_hooks_ask_before_a_config_change() -> Result<()> {
    let text = read("plugin/hooks/hooks.json")?;
    let found = Regex::new(r#""command": "((?:[^"\\]|\\.)*)""#).or_fail()?;
    let escape = Regex::new(r"\\(.)").or_fail()?;
    let commands: Vec<_> = found
        .captures_iter(&text)
        .filter_map(|hit| hit.get(1))
        .map(|hit| escape.replace_all(hit.as_str(), "$1"))
        .collect();
    let [edit, bash, _note, start] = commands.as_slice() else {
        return verify_that!(commands.len(), eq(4));
    };
    let none = Path::new(env!("CARGO_TARGET_TMPDIR")).join("hooks-none");
    let config = Path::new(env!("CARGO_TARGET_TMPDIR")).join("hooks-config");
    fs::create_dir_all(&none).or_fail()?;
    fs::create_dir_all(&config).or_fail()?;
    fs::write(config.join("jargonlint.toml"), "").or_fail()?;
    let cases = [
        (
            edit,
            r#"{"tool_input":{"file_path":"jargonlint.toml","old_string":"a"}}"#,
            true,
        ),
        (
            edit,
            r#"{"tool_input": {"file_path": "/repo/jargonlint.toml", "content": "a"}}"#,
            true,
        ),
        (
            edit,
            r#"{"tool_input":{"file_path":"README.md","new_string":"jargonlint.toml"}}"#,
            false,
        ),
        (
            bash,
            r#"{"tool_input":{"command":"jargonlint prune --word x","description":"jargonlint prune"}}"#,
            true,
        ),
        (
            bash,
            r#"{"tool_input":{"command":"jargonlint prune --dry-run --word x","description":"jargonlint prune"}}"#,
            false,
        ),
        (
            bash,
            r#"{"tool_input":{"command":"jargonlint prune --dry-run --word x && ~/.local/bin/jargonlint prune --word x"}}"#,
            true,
        ),
        (
            bash,
            r#"{"tool_input":{"command":"echo \"a\" && jargonlint prune"}}"#,
            true,
        ),
        (
            bash,
            r#"{"tool_input":{"command":"jargonlint -f unix"}}"#,
            false,
        ),
        (
            bash,
            r#"{"tool_input":{"command":"jargonlint -c jargonlint.toml prune"}}"#,
            true,
        ),
        (
            bash,
            r#"{"tool_input":{"command":"git push --dry-run; jargonlint prune --word x"}}"#,
            true,
        ),
        (
            bash,
            r#"{"tool_input":{"command":"jargonlint prune --dry-run\njargonlint prune"}}"#,
            true,
        ),
        (
            bash,
            r#"{"tool_input":{"command":"sed -i 's/max = 9/max = 20/' jargonlint.toml"}}"#,
            true,
        ),
        (
            bash,
            r#"{"tool_input":{"command":"echo 'common = []' > jargonlint.toml"}}"#,
            true,
        ),
        (
            bash,
            r#"{"tool_input":{"command":"cat jargonlint.toml"}}"#,
            false,
        ),
    ];
    for (command, input, ask) in cases {
        let (code, output) = hook(command, &none, input)?;
        verify_that!((input, code), eq((input, Some(0))))?;
        verify_that!(
            (input, output.contains(r#""permissionDecision":"ask""#)),
            eq((input, ask))
        )?;
        verify_that!((input, output.is_empty()), eq((input, !ask)))?;
    }
    verify_that!(hook(start, &none, "{}")?, eq(&(Some(0), Str::from(""))))?;
    let (code, rule) = hook(start, &config, "{}")?;
    verify_that!(code, some(eq(0)))?;
    verify_that!(
        rule.as_ref(),
        starts_with("Ask the user before each change")
    )
}
