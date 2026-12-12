use core::fmt::Write as _;

use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::path::Path;

use googletest::prelude::*;
use jargonlint::{Config, Lexeme, Lexer, Memo, ParserRepo, Parsing, SettingsRepo, Str, StrBuf};
use regex::Regex;
use toml::{Table, Value};

fn names(value: Option<&Value>) -> Vec<&str> {
    match value {
        Some(Value::Array(list)) => list.iter().filter_map(Value::as_str).collect(),
        other => other.and_then(Value::as_str).into_iter().collect(),
    }
}

fn render(language: &str, config: &Config, lexers: &Memo<Lexer>) -> Result<(StrBuf, Str)> {
    let lexer = ParserRepo::fetch(lexers, language, &config.syntax)
        .or_fail()?
        .or_fail()?;
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/tokens")
        .join(language);
    let input = fs::read_dir(&dir)
        .or_fail()?
        .filter_map(|entry| entry.ok().map(|found| found.path()))
        .find(|path| path.file_stem().is_some_and(|stem| stem == "input"))
        .or_fail()?;
    let text = Str::from_utf8(fs::read(input).or_fail()?).or_fail()?;
    let mut out = StrBuf::new();
    for lexeme in Parsing::lex(lexer, &text, &config.syntax) {
        let (start, end, label) = match lexeme {
            Lexeme::Token { start, end, index } => (
                start,
                end,
                Str::from(lexer.tokens.get(index).or_fail()?.as_ref()),
            ),
            Lexeme::Embed {
                start,
                end,
                holes: _holes,
                token: _token,
                language: inner,
            } => (start, end, inner),
        };
        let part = text.get(start..end).or_fail()?.escape_debug();
        writeln!(out, "{label}\t{part}").or_fail()?;
    }
    let golden = dir.join("tokens.txt");
    if env::var_os("JARGONLINT_UPDATE_SNAPSHOTS").is_some() {
        fs::write(&golden, out.as_str()).or_fail()?;
    }
    Ok((out, Str::from_utf8(fs::read(golden).or_fail()?).or_fail()?))
}

#[gtest]
fn each_parser_matches_its_golden_tokens() -> Result<()> {
    let defaults = SettingsRepo::config().or_fail()?;
    let fixtures =
        fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/tokens"))
            .or_fail()?
            .filter_map(|entry| Some(Str::from(entry.ok()?.file_name().to_str()?)))
            .collect::<BTreeSet<Str>>();
    let names = SettingsRepo::parsers()
        .iter()
        .map(|&(name, _text)| Str::from(name))
        .collect::<BTreeSet<Str>>();
    verify_that!(&fixtures, eq(&names))?;
    let lexers = Memo::default();
    for language in &names {
        let (got, want) = render(language, &defaults, &lexers)?;
        verify_that!(got.as_str(), eq(want.as_ref()))?;
    }
    Ok(())
}

#[gtest]
fn each_parser_uses_its_own_tokens_and_fits_its_groups() -> Result<()> {
    let defaults = SettingsRepo::config().or_fail()?;
    let base: Table = toml::from_str(defaults.syntax.parser.as_deref().or_fail()?).or_fail()?;
    for &(language, text) in SettingsRepo::parsers() {
        let table: Table = toml::from_str(text).or_fail()?;
        let mut used: BTreeSet<&str> = ["identifier", "keyword"]
            .into_iter()
            .flat_map(|key| names(table.get(key).or_else(|| base.get(key))))
            .collect();
        for region in table
            .get("regions")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            for key in ["groups", "hole", "scope", "token", "words"] {
                used.extend(names(region.get(key)));
            }
            let open =
                Regex::new(region.get("open").and_then(Value::as_str).or_fail()?).or_fail()?;
            let groups = names(region.get("groups")).len();
            verify_that!(
                (language, groups < open.captures_len()),
                eq((language, true))
            )?;
        }
        let unused: BTreeSet<&str> = table
            .get("tokens")
            .and_then(Value::as_table)
            .into_iter()
            .flat_map(Table::keys)
            .map(AsRef::as_ref)
            .filter(|token| !used.contains(token))
            .collect();
        verify_that!((language, unused), eq(&(language, BTreeSet::new())))?;
    }
    Ok(())
}
