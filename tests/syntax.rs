pub mod agreement;

use core::fmt::Write as _;

use std::collections::BTreeSet;
use std::fs;

use googletest::prelude::*;
use jargonlint::{
    Deserialization, FilePath, Memo, ParseService, Parsing, RunFault, SettingsRepo, Source,
    SpanKind, Str, StrBuf,
};

use crate::agreement::fixtures;

fn path_for(extension: &str) -> Str {
    let mut path = StrBuf::new();
    path.push_str("dir/file.");
    path.push_str(extension);
    path.take()
}

fn spans(path: &str, text: &str) -> Result<Vec<(SpanKind, Str)>> {
    let (config, _) = Deserialization::layered(
        SettingsRepo::defaults(),
        &SettingsRepo::builtin().or_fail()?.files,
        Source {
            path: FilePath::from("jargonlint.toml"),
            text: Str::from(""),
        },
    )
    .or_fail()?;
    ParseService::spans(
        &Memo::default(),
        &FilePath::from(path),
        text,
        &config.syntax,
    )
    .or_fail()?
    .into_iter()
    .filter(|span| span.kind != SpanKind::Skip)
    .map(|span| {
        Ok((
            span.kind,
            Str::from(text.get(span.start..span.end).or_fail()?),
        ))
    })
    .collect()
}

#[gtest]
fn an_unknown_end_is_one_text_span() -> Result<()> {
    verify_that!(
        spans("a.unknown", "{ not code }")?,
        elements_are![eq(&(SpanKind::Text, Str::from("{ not code }")))]
    )
}

#[gtest]
fn code_blocks_use_the_parser_their_tag_names() -> Result<()> {
    let comments = [
        ("a.mdx", "```rust\n// one\n```\n\n```nosuch\n// two\n```\n"),
        (
            "a.rst",
            ".. code-block:: python\n\n   # one\n\n.. code-block:: nosuch\n\n   # two\n",
        ),
        (
            "a.adoc",
            "[source,ruby]\n----\n# one\n----\n\n[source,nosuch]\n----\n# two\n----\n",
        ),
    ]
    .map(|(path, text)| {
        spans(path, text).map(|found| {
            found
                .into_iter()
                .filter(|(kind, _part)| *kind == SpanKind::Comment)
                .map(|(_kind, part)| part)
                .collect::<Vec<Str>>()
        })
    });
    for found in comments {
        verify_that!(
            found?,
            elements_are![eq(&Str::from("# one")).or(eq(&Str::from("// one")))]
        )?;
    }
    Ok(())
}

#[gtest]
fn an_unknown_end_uses_the_default_parser() -> Result<()> {
    let defaults = SettingsRepo::config().or_fail()?;
    let plain = defaults
        .syntax
        .files
        .get(&defaults.syntax.default)
        .or_fail()?;
    verify_that!(
        Parsing::language(&FilePath::from("a.unknown"), "", &defaults.syntax).map_err(RunFault)?,
        some(eq(plain.as_ref()))
    )
}

#[gtest]
fn a_file_tries_each_end_longest_first() -> Result<()> {
    verify_that!(
        FilePath::from("a.uu.vv.ww").ends(),
        elements_are![eq(&"uu.vv.ww"), eq(&"vv.ww"), eq(&"ww")]
    )
}

#[gtest]
fn a_dotted_key_maps_as_an_end() -> Result<()> {
    let defaults = SettingsRepo::config().or_fail()?;
    for (key, parser) in defaults
        .syntax
        .files
        .iter()
        .filter(|(key, _parser)| key.contains('.'))
    {
        let mut path = StrBuf::new();
        write!(path, "a.{key}").or_fail()?;
        verify_that!(
            (
                key,
                Parsing::language(&FilePath::from(path.as_str()), "", &defaults.syntax)
                    .map_err(RunFault)?
            ),
            eq((key, Some(parser.as_ref())))
        )?;
    }
    Ok(())
}

#[gtest]
fn json_names_and_values() -> Result<()> {
    verify_that!(
        spans("a.json", "{\"title\": \"some words\", \"count\": 1}")?,
        elements_are![
            eq(&(SpanKind::Name, Str::from("\"title\""))),
            eq(&(SpanKind::Quoted, Str::from("some words"))),
            eq(&(SpanKind::Name, Str::from("\"count\""))),
        ]
    )
}

#[gtest]
fn json_empty_quotes_leave_no_span() -> Result<()> {
    verify_that!(
        spans("a.json", "{\"title\": \"\"}")?,
        elements_are![eq(&(SpanKind::Name, Str::from("\"title\"")))]
    )
}

#[gtest]
fn rust_names_each_name_and_drops_keywords() -> Result<()> {
    verify_that!(
        spans(
            "a.rs",
            "// first line\n// second line\nstruct Item { field: Kind }\nfn main(input: u8) {\n    let total = \"some text\";\n}\n"
        )?,
        elements_are![
            eq(&(
                SpanKind::Comment,
                Str::from("// first line\n// second line")
            )),
            eq(&(SpanKind::Name, Str::from("Item"))),
            eq(&(SpanKind::Name, Str::from("field"))),
            eq(&(SpanKind::Name, Str::from("Kind"))),
            eq(&(SpanKind::Name, Str::from("main"))),
            eq(&(SpanKind::Name, Str::from("input"))),
            eq(&(SpanKind::Name, Str::from("u8"))),
            eq(&(SpanKind::Name, Str::from("total"))),
            eq(&(SpanKind::Quoted, Str::from("some text"))),
        ]
    )
}

#[gtest]
fn each_fixture_has_each_zork_in_a_span() -> Result<()> {
    let defaults = SettingsRepo::config().or_fail()?;
    let plain = defaults
        .syntax
        .files
        .get(&defaults.syntax.default)
        .or_fail()?
        .as_ref();
    let mut failed = Vec::with_capacity(usize::MIN);
    for (parser, path) in fixtures().or_fail()? {
        let name = path.to_str().or_fail()?;
        let text = Str::from_utf8(fs::read(&path).or_fail()?).or_fail()?;
        let parts = spans(name, &text)?;
        let found: usize = parts
            .iter()
            .map(|(_, part)| part.as_ref().matches("zork").count())
            .sum();
        let want = text.as_ref().matches("zork").count();
        let flat =
            parser.as_ref() != plain && parts.iter().all(|(kind, _)| *kind == SpanKind::Text);
        if found != want || flat {
            failed.push((Str::from(name), found, want));
        }
    }
    verify_that!(failed, is_empty())
}

#[gtest]
fn each_fixture_picks_the_parser_of_its_folder() -> Result<()> {
    let defaults = SettingsRepo::config().or_fail()?;
    let mut failed = Vec::with_capacity(usize::MIN);
    for (parser, path) in fixtures().or_fail()? {
        let name = path.to_str().or_fail()?;
        let text = Str::from_utf8(fs::read(&path).or_fail()?).or_fail()?;
        let picked =
            Parsing::language(&FilePath::from(name), &text, &defaults.syntax).map_err(RunFault)?;
        if picked != Some(parser.as_ref()) {
            failed.push(Str::from(name));
        }
    }
    verify_that!(failed, is_empty())
}

#[gtest]
fn detection_ignores_case() -> Result<()> {
    let defaults = SettingsRepo::config().or_fail()?;
    let mut known = 0;
    let mut failed = Vec::with_capacity(usize::MIN);
    let keys: BTreeSet<&Str> = defaults.syntax.files.keys().collect();
    for key in keys {
        let mut upper = StrBuf::new();
        key.chars()
            .flat_map(char::to_uppercase)
            .for_each(|ch| upper.push(ch));
        let [lower, upper] = [path_for(key), path_for(&upper.take())].map(|path| {
            Parsing::language(&FilePath::from(path.as_ref()), "", &defaults.syntax).ok()
        });
        if lower != upper {
            failed.push(Str::from(key.as_ref()));
        }
        known += usize::from(lower.is_some());
    }
    verify_that!(failed, is_empty())?;
    verify_that!(known, eq(defaults.syntax.files.len()))
}
