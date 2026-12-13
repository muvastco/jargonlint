use std::fs;
use std::path::Path;

use googletest::prelude::*;
use jargonlint::{
    AppError, Deserialization, Lexeme, Lexer, Parsing, RunError, SettingsRepo, Str, StrBuf,
};

fn demo() -> Result<Lexer> {
    load("demo")?.or_fail()
}

fn lexemes(text: &str) -> Result<Vec<(Str, Str)>> {
    let lexer = demo()?;
    let defaults = SettingsRepo::config().or_fail()?;
    Parsing::lex(&lexer, text, &defaults.syntax)
        .into_iter()
        .map(|lexeme| {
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
                    language,
                } => (start, end, language),
            };
            Ok((Str::from(text.get(start..end).or_fail()?), label))
        })
        .collect()
}

fn load(name: &str) -> Result<AppError<Lexer>> {
    let base = SettingsRepo::config().or_fail()?.syntax.parser.or_fail()?;
    Ok(Deserialization::lexer(name, &[&base, &source(name)?]))
}

fn pair(text: &str, label: &str) -> (Str, Str) {
    (Str::from(text), Str::from(label))
}

fn source(name: &str) -> Result<Str> {
    let mut file = StrBuf::new();
    file.push_str(name);
    file.push_str(".toml");
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/lexer")
        .join(file.as_str());
    Str::from_utf8(fs::read(path).or_fail()?).or_fail()
}

#[gtest]
fn block_comments_nest() -> Result<()> {
    verify_that!(
        lexemes("/* a /* b */ c */ e")?,
        elements_are![
            eq(&pair("/* a /* b */ c */", "comment")),
            eq(&pair("e", "identifier")),
        ]
    )
}

#[gtest]
fn braces_in_an_open_count_for_the_close() -> Result<()> {
    verify_that!(
        lexemes("${f a {k: b} g} e")?,
        elements_are![
            eq(&pair("a", "raw")),
            eq(&pair("k", "keyword")),
            eq(&pair("b", "raw")),
            eq(&pair("g", "raw")),
            eq(&pair("f", "keyword")),
            eq(&pair("e", "identifier")),
        ]
    )
}

#[gtest]
fn close_templates_use_the_open_groups() -> Result<()> {
    verify_that!(
        lexemes("r##\"a \"# b\"## e")?,
        elements_are![
            eq(&pair("r##\"a \"# b\"##", "raw")),
            eq(&pair("e", "identifier")),
        ]
    )
}

#[gtest]
fn embeds_hand_the_body_on() -> Result<()> {
    verify_that!(
        lexemes("<<<{\"k\": 1}>>> x")?,
        elements_are![
            eq(&pair("{\"k\": 1}", "inner")),
            eq(&pair("x", "identifier")),
        ]
    )
}

#[gtest]
fn empty_nest_opens_step_on() -> Result<()> {
    let lexer = load("empty-nest")?.or_fail()?;
    let defaults = SettingsRepo::config().or_fail()?;
    verify_that!(
        Parsing::lex(&lexer, "a } b", &defaults.syntax),
        not(is_empty())
    )
}

#[gtest]
fn escapes_skip_the_closer() -> Result<()> {
    verify_that!(
        lexemes("\"a \\\" b\" e")?,
        elements_are![
            eq(&pair("\"a \\\" b\"", "string")),
            eq(&pair("e", "identifier")),
        ]
    )
}

#[gtest]
fn groups_take_their_own_token() -> Result<()> {
    verify_that!(
        lexemes("@tag")?,
        elements_are![eq(&pair("tag", "identifier"))]
    )
}

#[gtest]
fn groups_win_over_the_fill() -> Result<()> {
    verify_that!(
        lexemes("[k v] x")?,
        elements_are![
            eq(&pair("[k v]", "string")),
            eq(&pair("k", "keyword")),
            eq(&pair("x", "identifier")),
        ]
    )
}

#[gtest]
fn holes_win_over_the_groups() -> Result<()> {
    verify_that!(
        lexemes("%a b")?,
        elements_are![eq(&pair("a b", "string")), eq(&pair("b", "keyword"))]
    )
}

#[gtest]
fn holes_name_words_in_the_body() -> Result<()> {
    verify_that!(
        lexemes("'x %(name) y'")?,
        elements_are![
            eq(&pair("'x %(name) y'", "string")),
            eq(&pair("name", "identifier")),
        ]
    )
}

#[gtest]
fn holes_take_the_first_group_that_matched() -> Result<()> {
    verify_that!(
        lexemes("'x %<name> y'")?,
        elements_are![
            eq(&pair("'x %<name> y'", "string")),
            eq(&pair("name", "identifier")),
        ]
    )
}

#[gtest]
fn hole_lists_give_each_group_its_own_kind() -> Result<()> {
    verify_that!(
        lexemes("`x <name> y!`")?,
        elements_are![
            eq(&pair("`x <name> y!`", "string")),
            eq(&pair("<", "keyword")),
            eq(&pair("name", "identifier")),
            eq(&pair(">", "keyword")),
            eq(&pair("!", "number")),
        ]
    )
}

#[gtest]
fn hole_lists_need_a_holes_group_each_and_no_interpolate() -> Result<()> {
    let errors = ["hole-count", "hole-list-no-holes", "hole-list-interpolate"]
        .into_iter()
        .map(|name| {
            Ok(matches!(
                load(name)?,
                Err(RunError::Hole {
                    language: _language,
                    open: _open
                })
            ))
        })
        .collect::<Result<Vec<_>>>()?;
    verify_that!(errors, elements_are![eq(&true), eq(&true), eq(&true)])
}

#[gtest]
fn indent_regions_end_at_the_outdent() -> Result<()> {
    verify_that!(
        lexemes("block: one\n  two\nthree")?,
        elements_are![
            eq(&pair("block: one\n  two\n", "string")),
            eq(&pair("three", "identifier")),
        ]
    )
}

#[gtest]
fn interpolation_lexes_up_to_the_brace() -> Result<()> {
    verify_that!(
        lexemes("\"a ${b {k}} d\" e")?,
        elements_are![
            eq(&pair("b", "identifier")),
            eq(&pair("k", "identifier")),
            eq(&pair("\"a ${", "string")),
            eq(&pair("} d\"", "string")),
            eq(&pair("e", "identifier")),
        ]
    )
}

#[gtest]
fn keywords_after_a_member_are_names() -> Result<()> {
    verify_that!(
        lexemes("let x = y.let")?,
        elements_are![
            eq(&pair("let", "keyword")),
            eq(&pair("x", "identifier")),
            eq(&pair("y", "identifier")),
            eq(&pair("let", "identifier")),
        ]
    )
}

#[gtest]
fn line_bodies_lex_their_words_from_the_spare_group() -> Result<()> {
    verify_that!(
        lexemes("v := x $y \\\n z\nw")?,
        elements_are![
            eq(&pair("$y", "number")),
            eq(&pair("z", "number")),
            eq(&pair("v", "identifier")),
            eq(&pair("w", "identifier")),
        ]
    )
}

#[gtest]
fn line_comments_end_at_the_newline() -> Result<()> {
    verify_that!(
        lexemes("a # note\nb")?,
        elements_are![
            eq(&pair("a", "identifier")),
            eq(&pair("# note", "comment")),
            eq(&pair("b", "identifier")),
        ]
    )
}

#[gtest]
fn line_strings_stop_at_the_newline() -> Result<()> {
    verify_that!(
        lexemes("\"abc\ne")?,
        elements_are![eq(&pair("abc", "identifier")), eq(&pair("e", "identifier"))]
    )
}

#[gtest]
fn numbers_are_one_token() -> Result<()> {
    verify_that!(
        lexemes("x1 12ab")?,
        elements_are![eq(&pair("x1", "identifier")), eq(&pair("12ab", "number"))]
    )
}

#[gtest]
fn word_bodies_take_the_region_word_token() -> Result<()> {
    verify_that!(
        lexemes("${f a {b} k} e")?,
        elements_are![
            eq(&pair("a", "raw")),
            eq(&pair("b", "raw")),
            eq(&pair("k", "raw")),
            eq(&pair("f", "keyword")),
            eq(&pair("e", "identifier")),
        ]
    )
}

#[gtest]
fn word_bodies_stop_at_the_expanded_close() -> Result<()> {
    verify_that!(
        lexemes("$q$ a $q$ b")?,
        elements_are![
            eq(&pair("a", "raw")),
            eq(&pair("q", "keyword")),
            eq(&pair("b", "identifier")),
        ]
    )
}

#[gtest]
fn word_bodies_cut_short_by_a_brace_end_at_the_brace() -> Result<()> {
    verify_that!(
        lexemes("$q$ a } \u{e9}")?,
        elements_are![
            eq(&pair("a", "raw")),
            eq(&pair("q", "keyword")),
            eq(&pair("\u{e9}", "identifier")),
        ]
    )
}

#[gtest]
fn unknown_token_names_fail_to_load() -> Result<()> {
    verify_that!(load("unknown-token")?.is_err(), eq(true))
}

#[gtest]
fn scoped_regions_open_only_in_their_word_bodies() -> Result<()> {
    verify_that!(
        lexemes("${k ~x} ~y")?,
        elements_are![
            eq(&pair("~x", "comment")),
            eq(&pair("k", "keyword")),
            eq(&pair("y", "identifier")),
        ]
    )
}
