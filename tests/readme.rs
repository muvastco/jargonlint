mod snapshot;

use core::fmt::Write as _;

use googletest::prelude::*;
use jargonlint::StrBuf;
use regex::Regex;

use snapshot::{check, ends, path, read};

fn readme(text: &str, count: usize) -> Result<StrBuf> {
    let mut line = StrBuf::new();
    write!(line, "${{1}}{count} $2").or_fail()?;
    let counted = Regex::new(r"(The lint has |\* )\d+ (parsers|file types)").or_fail()?;
    let _found = counted.find(text).or_fail()?;
    let mut out = StrBuf::new();
    out.push_str(&counted.replace_all(text, line.as_str()));
    Ok(out)
}

#[gtest]
fn readme_counts_the_parsers() -> Result<()> {
    let found = ends()?;
    let file = path("README.md");
    let want = readme(&read(&file)?, found.len())?;
    check(&file, &want)
}
