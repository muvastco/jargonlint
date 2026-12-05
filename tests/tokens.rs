use core::fmt::Write as _;

use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::path::Path;

use googletest::prelude::*;
use jargonlint::{Lexeme, Parsers, Rules, SettingsRepo, Str, StrBuf};

fn render(language: &str, rules: &Rules, parsers: &Parsers) -> Result<(StrBuf, Str)> {
    let lexer = parsers.fetch(language, &rules.syntax).or_fail()?;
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
    for lexeme in lexer.lex(&text, &rules.syntax) {
        let (start, end, label) = match lexeme {
            Lexeme::Token { start, end, index } => {
                (start, end, lexer.tokens.get(index).or_fail()?.as_ref())
            }
            Lexeme::Embed {
                start,
                end,
                holes: _holes,
                language: inner,
            } => (start, end, inner),
        };
        let part = text.get(start..end).or_fail()?.escape_debug();
        writeln!(out, "{label}\t{part}").or_fail()?;
    }
    let golden = dir.join("tokens.txt");
    if env::var_os("JARGONLINT_BLESS").is_some() {
        fs::write(&golden, out.as_str()).or_fail()?;
    }
    Ok((out, Str::from_utf8(fs::read(golden).or_fail()?).or_fail()?))
}

#[gtest]
fn each_parser_matches_its_golden_tokens() -> Result<()> {
    let rules = SettingsRepo::rules().or_fail()?;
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
    let parsers = Parsers::new(SettingsRepo::parsers());
    for language in &names {
        let (got, want) = render(language, &rules, &parsers)?;
        verify_that!(got.as_str(), eq(want.as_ref()))?;
    }
    Ok(())
}
