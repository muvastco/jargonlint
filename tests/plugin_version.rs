use std::fs;
use std::path::Path;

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
