use std::collections::BTreeSet;

use googletest::prelude::*;
use jargonlint::{
    Deserialization, FilePath, Memo, ParseService, Parsing, SettingsRepo, Source, SpanKind, Str,
    StrBuf,
};

const PICKS: [(&str, &str); 41] = [
    ("dir/.Rprofile", "r"),
    ("dir/.clang-format", "yaml"),
    ("dir/.editorconfig", "ini"),
    ("dir/.emacs", "elisp"),
    ("dir/.envrc", "bash"),
    ("dir/.zprofile", "zsh"),
    ("dir/BUILD", "starlark"),
    ("dir/BUILD.bazel", "starlark"),
    ("dir/Containerfile", "dockerfile"),
    ("dir/GNUmakefile", "make"),
    ("dir/Gemfile", "ruby"),
    ("dir/a.S", "asm"),
    ("dir/a.asd", "commonlisp"),
    ("dir/a.cc", "cpp"),
    ("dir/a.cljs", "clojure"),
    ("dir/a.csproj", "xml"),
    ("dir/a.feature", "gherkin"),
    ("dir/a.hsc", "haskell"),
    ("dir/a.ipynb", "json"),
    ("dir/a.less", "scss"),
    ("dir/a.pgsql", "sql"),
    ("dir/a.phtml", "php"),
    ("dir/a.po", "gettext"),
    ("dir/a.psm1", "powershell"),
    ("dir/a.pyi", "python"),
    ("dir/a.rockspec", "lua"),
    ("dir/a.rst", "rst"),
    ("dir/a.sld", "scheme"),
    ("dir/a.svh", "verilog"),
    ("dir/a.tex", "tex"),
    ("dir/a.tfvars", "hcl"),
    ("dir/a.twig", "jinja2"),
    ("dir/a.xhtml", "html"),
    ("dir/build.gradle", "groovy"),
    ("dir/build.sbt", "scala"),
    ("dir/ls.1", "roff"),
    ("dir/meson.build", "meson"),
    ("dir/meson.options", "meson"),
    ("dir/meson_options.txt", "meson"),
    ("dir/notes.mdx", "markdown"),
    ("dir/notes.txt", "text"),
];

fn path_for(extension: &str) -> Str {
    let mut path = StrBuf::new();
    path.push_str("dir/file.");
    path.push_str(extension);
    path.take()
}

fn spans(path: &str, text: &str) -> Result<Vec<(SpanKind, Str)>> {
    let (config, _) = Deserialization::layered(
        SettingsRepo::defaults(),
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
        &config.rules.syntax,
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
fn an_unknown_end_uses_the_text_parser() -> Result<()> {
    let rules = SettingsRepo::rules().or_fail()?;
    verify_that!(
        Parsing::language(&FilePath::from("a.unknown"), "", &rules.syntax),
        some(eq("text"))
    )
}

#[gtest]
fn each_file_picks_its_parser() -> Result<()> {
    let rules = SettingsRepo::rules().or_fail()?;
    let picked: Vec<(&str, Option<&str>)> = PICKS
        .iter()
        .map(|&(path, _parser)| {
            (
                path,
                Parsing::language(&FilePath::from(path), "", &rules.syntax),
            )
        })
        .collect();
    let want: Vec<(&str, Option<&str>)> = PICKS
        .iter()
        .map(|&(path, parser)| (path, Some(parser)))
        .collect();
    verify_that!(picked, eq(&want))
}

#[gtest]
fn clashing_ends_sniff_the_text() -> Result<()> {
    let rules = SettingsRepo::rules().or_fail()?;
    let cases = [
        (
            "a.h",
            "#import <Foundation/Foundation.h>\n@interface A : NSObject\n@end\n",
            Some("objc"),
        ),
        ("a.h", "namespace a {\nclass B {};\n}\n", Some("cpp")),
        ("a.h", "int a(void);\n", Some("c")),
        ("a.inc", "<?php\necho 1;\n", Some("php")),
        ("a.inc", "plain words\n", Some("text")),
        ("a.pl", "a(X) :- b(X).\n", Some("prolog")),
        ("a.pl", "print 1;\n", Some("text")),
        ("a.cls", "\\NeedsTeXFormat{LaTeX2e}\n", Some("tex")),
        ("a.m", "@interface A\n@end\n", Some("objc")),
        ("a.m", "function a = f()\nend\n", Some("matlab")),
        ("a.sls", "base:\n  '*':\n    - core\n", Some("yaml")),
    ];
    let picked: Vec<Option<&str>> = cases
        .iter()
        .map(|&(path, text, _parser)| Parsing::language(&FilePath::from(path), text, &rules.syntax))
        .collect();
    let want: Vec<Option<&str>> = cases.iter().map(|&(_path, _text, parser)| parser).collect();
    verify_that!(picked, eq(&want))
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
    use std::fs;

    let rules = SettingsRepo::rules().or_fail()?;
    let plain = rules
        .syntax
        .files
        .get(&rules.syntax.default)
        .or_fail()?
        .as_ref();
    let mut failed = Vec::new();
    for entry in fs::read_dir("tests/fixtures/syntax").or_fail()? {
        let path = entry.or_fail()?.path();
        let name = path.to_str().or_fail()?;
        let parsed = Parsing::language(&FilePath::from(name), "", &rules.syntax) != Some(plain);
        let text = Str::from_utf8(fs::read(&path).or_fail()?).or_fail()?;
        let parts = spans(name, &text)?;
        let found: usize = parts
            .iter()
            .map(|(_, part)| part.as_ref().matches("zork").count())
            .sum();
        let want = text.as_ref().matches("zork").count();
        if found != want || (parsed && parts.iter().all(|(kind, _)| *kind == SpanKind::Text)) {
            failed.push((Str::from(name), found, want));
        }
    }
    verify_that!(failed, is_empty())
}

#[gtest]
fn detection_ignores_case() -> Result<()> {
    let rules = SettingsRepo::rules().or_fail()?;
    let mut known = 0;
    let mut failed = Vec::new();
    let keys: BTreeSet<&Str> = rules.syntax.files.keys().collect();
    for key in keys {
        let mut upper = StrBuf::new();
        key.chars()
            .flat_map(char::to_uppercase)
            .for_each(|ch| upper.push(ch));
        let [lower, upper] = [path_for(key), path_for(&upper.take())]
            .map(|path| Parsing::language(&FilePath::from(path.as_ref()), "", &rules.syntax));
        if lower != upper {
            failed.push(Str::from(key.as_ref()));
        }
        known += usize::from(lower.is_some());
    }
    verify_that!(failed, is_empty())?;
    verify_that!(known, eq(rules.syntax.files.len()))
}
