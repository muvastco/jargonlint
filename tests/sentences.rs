use core::fmt::Write as _;

use googletest::prelude::*;
use jargonlint::{
    Deserialization, FilePath, Lexer, Lint, Memo, ParseService, ParserRepo, Parsing, Pattern,
    PickTree, Region, Set, SettingsRepo, Source, Str, StrBuf, SyllableRepo,
};

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    path: Box<str>,
    region: usize,
    sentences: Vec<Graded>,
    text: Box<str>,
}

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Cases {
    case: Vec<Case>,
}

#[derive(Debug, PartialEq, Eq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Graded {
    line: usize,
    text: Box<str>,
}

fn cases() -> Result<Vec<Case>> {
    Ok(
        toml::from_str::<Cases>(include_str!("fixtures/sentences.toml"))
            .or_fail()?
            .case,
    )
}

fn graded(lint: &Lint, lexer: &Lexer, region: &Region) -> bool {
    region
        .token
        .iter()
        .chain(&region.groups)
        .filter_map(|&token| lexer.kinds.get(token))
        .any(|kind| lint.config.syntax.grade.contains(kind))
}

fn has_holes(region: &Region) -> bool {
    !region.hole.is_empty() && (region.holes.is_some() || region.interpolate.is_some())
}

fn lint(user: &str) -> Result<Lint> {
    let mut config = Deserialization::layered(
        SettingsRepo::defaults(),
        &SettingsRepo::builtin().or_fail()?.files,
        Source {
            path: FilePath::from("jargonlint.toml"),
            text: Str::from(user),
        },
    )
    .or_fail()?
    .0;
    config.words.skip_shorter_than = 4;
    config.words.skip_longer_than = 30;
    config.comments.keep = Vec::with_capacity(usize::MIN);
    config.output.cut_quotes_longer_than = 60;
    Ok(Lint {
        name_pick: PickTree::new(&config.files, &[], &[]).or_fail()?,
        text_pick: PickTree::new(&config.files, &[], &[]).or_fail()?,
        symbol_pick: PickTree::new(&config.files, &[Str::from("**")], &[]).or_fail()?,
        dictionary: SyllableRepo::dictionary(),
        grade_rules: None,
        config,
        strip: Vec::with_capacity(usize::MIN),
        symbols: Set::new(),
        terms: None,
        words: Set::new(),
    })
}

fn opens(region: &Region, text: &str) -> bool {
    let matched = |holes: &Pattern| {
        text.match_indices('\n')
            .map(|(at, _newline)| at + 1)
            .chain([usize::MIN])
            .filter_map(|at| text.get(at..))
            .any(|rest| holes.is_match(rest) || holes.is_match(rest.trim_end()))
    };
    region.open.is_match(text)
        && (region.holes.as_ref().is_some_and(matched)
            || region
                .interpolate
                .as_ref()
                .is_some_and(|open| text.contains(open.as_ref())))
}

#[gtest]
fn each_case_grades_the_sentences_on_its_list() -> Result<()> {
    let lint = lint("")?;
    let lexers = Memo::default();
    let mut failed = StrBuf::new();
    for (at, case) in cases()?.into_iter().enumerate() {
        let path = FilePath::from(case.path.as_ref());
        let language = Parsing::language(&path, &case.text, &lint.config.syntax)
            .or_fail()?
            .or_fail()?;
        let lexer = ParserRepo::fetch(&lexers, language, &lint.config.syntax)
            .or_fail()?
            .or_fail()?;
        let used = lexer
            .regions
            .get(case.region)
            .is_some_and(|region| has_holes(region) && opens(region, &case.text));
        let spans =
            ParseService::spans(&lexers, &path, &case.text, &lint.config.syntax).or_fail()?;
        let found: Vec<Graded> = lint
            .graded(&case.text, &spans)
            .into_iter()
            .map(|sentence| Graded {
                line: sentence.line,
                text: Box::from(sentence.text.as_ref()),
            })
            .collect();
        if !used {
            writeln!(
                failed,
                "case {at}, {language} {}: the region does not hole the text",
                case.region
            )
            .or_fail()?;
        }
        if found != case.sentences {
            writeln!(failed, "case {at}, {language} {}:", case.region).or_fail()?;
            for sentence in &found {
                writeln!(failed, "  {}: {}", sentence.line, sentence.text).or_fail()?;
            }
        }
    }
    verify_that!(failed.as_str(), eq(""))
}

fn sentences(users: &[&str], path: &str, text: &str) -> Result<Vec<Vec<Str>>> {
    let path = FilePath::from(path);
    users
        .iter()
        .map(|user| {
            let lint = lint(user)?;
            let spans = ParseService::spans(&Memo::default(), &path, text, &lint.config.syntax)
                .or_fail()?;
            Ok(lint
                .graded(text, &spans)
                .into_iter()
                .map(|sentence| sentence.text)
                .collect())
        })
        .collect()
}

#[gtest]
fn join_sets_the_kinds_a_sentence_runs_through() -> Result<()> {
    verify_that!(
        sentences(
            &["", "[syntax]\njoin = []\n"],
            "a.md",
            "Your total is `sum` for the day.\n"
        )?,
        elements_are![
            elements_are![eq("Your total is for the day.")],
            elements_are![eq("Your total is"), eq("for the day.")],
        ]
    )
}

#[gtest]
fn gap_kinds_and_gap_set_the_code_a_sentence_runs_over() -> Result<()> {
    verify_that!(
        sentences(
            &[
                "",
                "[syntax]\ngap_kinds = []\n",
                "[words]\ngap = '\\A\\z'\n",
            ],
            "a.rtf",
            "{\\rtf1 Your total is \\b sum\\b0 for the day.}\n"
        )?,
        elements_are![
            elements_are![eq("Your total is sum for the day.}")],
            elements_are![eq("Your total is sum for the day.")],
            elements_are![eq("Your total is sum for the day.")],
        ]
    )
}

#[gtest]
fn each_hole_in_graded_text_has_a_case() -> Result<()> {
    let lint = lint("")?;
    let lexers = Memo::default();
    let mut covered = Set::new();
    for case in cases()? {
        let path = FilePath::from(case.path.as_ref());
        if let Some(language) =
            Parsing::language(&path, &case.text, &lint.config.syntax).or_fail()?
        {
            covered.0.extend([(Str::from(language), case.region)]);
        }
    }
    let mut missing = StrBuf::new();
    for &(language, _text) in SettingsRepo::parsers() {
        let lexer = ParserRepo::fetch(&lexers, language, &lint.config.syntax)
            .or_fail()?
            .or_fail()?;
        for (index, region) in lexer.regions.iter().enumerate() {
            if has_holes(region)
                && graded(&lint, lexer, region)
                && !covered.0.contains(&(Str::from(language), index))
            {
                writeln!(missing, "{language} {index}").or_fail()?;
            }
        }
    }
    verify_that!(missing.as_str(), eq(""))
}
