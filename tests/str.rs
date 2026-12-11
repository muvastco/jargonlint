use core::fmt::Write as _;

use googletest::prelude::*;
use jargonlint::{Str, StrBuf};

#[gtest]
fn str_api() -> Result<()> {
    let long = "The service restarts when the config file changes.";
    verify_that!(Str::from("word"), eq("word"))?;
    verify_that!(Str::from(long), eq(long))?;
    verify_that!(Str::lowercase("CaF\u{c9} \u{3a3}"), eq("caf\u{e9} \u{3c3}"))?;
    verify_that!(Str::from_utf8(Vec::from(*b"ok")).ok(), some(eq("ok")))?;
    verify_that!(Str::from_utf8(Vec::from(*b"\xff")).is_err(), eq(true))?;
    verify_that!("glob".parse::<Str>().ok(), some(eq("glob")))?;
    verify_that!(Str::from("x").len(), eq(1))
}

#[gtest]
fn str_buf_api() -> Result<()> {
    let mut buf = StrBuf::new();
    verify_that!(buf.is_empty(), eq(true))?;
    buf.push('a');
    buf.push_str("bc");
    write!(buf, "{}", 12).or_fail()?;
    verify_that!(buf.as_str(), eq("abc12"))?;
    verify_that!(buf.take(), eq("abc12"))?;
    verify_that!(buf.is_empty(), eq(true))?;
    (0..10).for_each(|_| buf.push_str("long word "));
    buf.clear();
    verify_that!(buf.as_str(), eq(""))?;
    buf.push_str("next");
    verify_that!(buf.take(), eq("next"))
}

#[gtest]
fn str_from_toml() -> Result<()> {
    let (config, _) = jargonlint::Deserialization::layered(
        jargonlint::SettingsRepo::defaults(),
        &jargonlint::SettingsRepo::builtin().or_fail()?.files,
        jargonlint::Source {
            path: jargonlint::FilePath::from("jargonlint.toml"),
            text: Str::from("[text]\ncheck = [\"*.md\"]\n[words]\ncommon = [\"Word\"]\n"),
        },
    )
    .or_fail()?;
    verify_that!(config.text.check.first(), some(eq("*.md")))?;
    verify_that!(config.words.common.first(), some(eq("Word")))
}
