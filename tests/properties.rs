use core::fmt::Write as _;
use core::time::Duration;
use std::fs;
use std::sync::mpsc::{self, Sender};
use std::thread;

use googletest::prelude::*;
use jargonlint::{
    AppError, Config, ConfigCheck, Deserialization, FilePath, GradeRules, Hit, Lint, Num, Parsers,
    Problem, ReadingLevel, Rules, RunError, Set, SettingsRepo, Source, Str, StrBuf, SyllableRepo,
    Tokenization, Traversal,
};
use proptest::collection::vec;
use proptest::option::weighted;
use proptest::prelude::{BoxedStrategy, Just, Strategy as _, any, prop_oneof};
use proptest::sample::select;
use proptest::test_runner::{Config as Cases, TestCaseError, TestRunner};
use toml::{Table, Value};

const CHARS: [char; 24] = [
    'a',
    'b',
    'z',
    'A',
    'B',
    'Z',
    ' ',
    '\'',
    '\\',
    '_',
    '1',
    '.',
    '\u{e9}',
    '\u{c9}',
    '\u{df}',
    '\u{130}',
    '\u{131}',
    '\u{1c5}',
    '\u{3a3}',
    '\u{3c3}',
    '\u{3c2}',
    '\u{301}',
    '\u{4e2d}',
    '\u{1f600}',
];
const STRESS: [&str; 16] = [
    "\"",
    "'",
    "/*",
    "<!--",
    "{{",
    "${",
    "r#\"",
    "\"\"\"",
    "((((((((",
    "\0",
    "\r\n",
    "\u{feff}",
    "\u{301}",
    "\u{1f600}",
    "#!/usr/bin/env python\n",
    "zork",
];
const TOKENS: [&str; 24] = [
    "# ",
    "- ",
    "1. ",
    "```",
    "~~~",
    "    ",
    "| a | b |",
    "<b>",
    "</div>",
    "`code`",
    "[x](y)",
    "https://x.io",
    "_a_",
    "__b__",
    "word ",
    "Some ",
    "text",
    ". ",
    "? ",
    "! ",
    "",
    "\t",
    "---",
    "\u{e9}t\u{e9} ",
];

#[derive(Clone, Copy, Debug)]
enum Edit {
    Cut(usize),
    Delete(usize, usize),
    Insert(usize, &'static str),
    Repeat(usize, usize, usize),
    Splice(usize, usize, usize, usize),
}

type Field = (
    &'static str,
    BoxedStrategy<Value>,
    BoxedStrategy<Value>,
    fn(&Config) -> Option<Value>,
);

type Pick = (&'static str, bool, Value);

type Spoil = (&'static str, Value);

#[derive(Debug)]
enum Step {
    Case(Str),
    Done(Result<Vec<Str>>),
}

fn chars(list: &[char]) -> Value {
    Value::Array(
        list.iter()
            .map(|ch| Value::from(&*ch.encode_utf8(&mut [0_u8; 4])))
            .collect(),
    )
}

fn checked(lint: &Lint, text: &str) -> Vec<(usize, Str)> {
    lint.check(FilePath::from("a.txt"), text)
        .hits
        .into_iter()
        .filter_map(|found| {
            if let Problem::UnknownWord {
                word,
                kind: _unused,
            } = found.problem
            {
                Some((found.col, word))
            } else {
                None
            }
        })
        .collect()
}

fn config() -> Cases {
    Cases {
        failure_persistence: None,
        ..Cases::default()
    }
}

fn edits(fixtures: usize) -> BoxedStrategy<Vec<Edit>> {
    vec(
        prop_oneof![
            1_u32 => any::<usize>().prop_map(Edit::Cut),
            1_u32 => (any::<usize>(), any::<usize>()).prop_map(|(start, end)| Edit::Delete(start, end)),
            3_u32 => (any::<usize>(), select(STRESS.as_slice())).prop_map(|(at, token)| Edit::Insert(at, token)),
            2_u32 => (any::<usize>(), any::<usize>(), 2..8_usize)
                .prop_map(|(start, end, times)| Edit::Repeat(start, end, times)),
            3_u32 => (any::<usize>(), 0..fixtures, any::<usize>(), any::<usize>())
                .prop_map(|(at, from, start, end)| Edit::Splice(at, from, start, end)),
        ],
        1..5_usize,
    )
    .boxed()
}

fn expected(line: &str, rules: &Rules) -> Vec<(usize, Str)> {
    let text = &rules.text;
    let mut found = Vec::new();
    let mut current = StrBuf::new();
    let mut start = text.first_col;
    let mut prev: Option<char> = None;
    let mut chars = line.chars().zip(text.first_col..).peekable();
    while let Some((ch, col)) = chars.next() {
        let next = chars.peek().map(|&(after, _)| after);
        if ch == text.escape && next.is_some_and(char::is_alphabetic) {
            take(&mut current, start, &mut found);
            let _: Option<(char, usize)> = chars.next();
            prev = None;
            continue;
        }
        let apostrophe = ch == '\''
            && prev.is_some_and(char::is_alphabetic)
            && next.is_some_and(char::is_alphabetic);
        if !ch.is_alphabetic() && !apostrophe {
            take(&mut current, start, &mut found);
            prev = None;
            continue;
        }
        if prev.is_some_and(|before| split_at(before, ch, next)) {
            take(&mut current, start, &mut found);
        }
        if current.is_empty() {
            start = col;
        }
        current.push(ch);
        prev = Some(ch);
    }
    take(&mut current, start, &mut found);
    found
}

fn few() -> Cases {
    let all = config();
    Cases {
        cases: all.cases.div_ceil(4_u32),
        ..all
    }
}

fn fields() -> Vec<Field> {
    vec![
        (
            "output.cut_quotes_longer_than",
            (1..500_i64).prop_map(Value::Integer).boxed(),
            Just(Value::Integer(0)).boxed(),
            |config| int(config.output.cut_quotes_longer_than),
        ),
        (
            "words.skip_longer_than",
            (1..500_i64).prop_map(Value::Integer).boxed(),
            Just(Value::Integer(0)).boxed(),
            |config| int(config.words.skip_longer_than),
        ),
        (
            "readability.max_words",
            (1..500_i64).prop_map(Value::Integer).boxed(),
            Just(Value::Integer(0)).boxed(),
            |config| int(config.readability.max_words),
        ),
        (
            "readability.max_file_bytes",
            (1..100_000_i64).prop_map(Value::Integer).boxed(),
            Just(Value::Integer(0)).boxed(),
            |config| int(config.readability.max_file_bytes),
        ),
        (
            "files.skip_larger_than_bytes",
            (1..100_000_i64).prop_map(Value::Integer).boxed(),
            Just(Value::Integer(0)).boxed(),
            |config| {
                i64::try_from(config.files.skip_larger_than_bytes)
                    .ok()
                    .map(Value::Integer)
            },
        ),
        (
            "files.skip_smaller_than_bytes",
            (1..100_000_i64).prop_map(Value::Integer).boxed(),
            Just(Value::Integer(0)).boxed(),
            |config| {
                i64::try_from(config.files.skip_smaller_than_bytes)
                    .ok()
                    .map(Value::Integer)
            },
        ),
        (
            "readability.formulas_over_grade",
            (1..=5_i64).prop_map(Value::Integer).boxed(),
            prop_oneof![Just(0_i64), 6..i64::MAX]
                .prop_map(Value::Integer)
                .boxed(),
            |config| int(config.readability.formulas_over_grade),
        ),
        (
            "rules.rounding_scale",
            (1.0..1e12_f64).prop_map(Value::Float).boxed(),
            prop_oneof![Just(0.0_f64), Just(-0.0_f64), -1e12..1.0_f64]
                .prop_map(Value::Float)
                .boxed(),
            |config| Some(Value::Float(config.rules.rounding_scale.0)),
        ),
        (
            "rules.formulas.smog_sample",
            prop_oneof![Just(-0.0_f64), 0.0..1e6_f64]
                .prop_map(Value::Float)
                .boxed(),
            (-1e12..-1e-9_f64).prop_map(Value::Float).boxed(),
            |config| Some(Value::Float(config.rules.formulas.smog_sample.0)),
        ),
        (
            "rules.formulas.polysyllable",
            (1..10_i64).prop_map(Value::Integer).boxed(),
            Just(Value::Integer(0)).boxed(),
            |config| int(config.rules.formulas.polysyllable),
        ),
        (
            "rules.syllables.min_per_word",
            (1..5_i64).prop_map(Value::Integer).boxed(),
            Just(Value::Integer(0)).boxed(),
            |config| int(config.rules.syllables.min_per_word),
        ),
        (
            "rules.syllables.vowels",
            vec(select(CHARS.as_slice()), 1..6_usize)
                .prop_map(|list| chars(&list))
                .boxed(),
            Just(Value::Array(Vec::new())).boxed(),
            |config| Some(chars(&config.rules.syllables.vowels)),
        ),
        (
            "rules.text.sentence_ends",
            "[.?!;:]{1,3}".prop_map(Value::from).boxed(),
            Just(Value::from("")).boxed(),
            |config| Some(Value::from(config.rules.text.sentence_ends.as_ref())),
        ),
    ]
}

fn fixtures() -> Result<Vec<(Str, Str)>> {
    let mut found = Vec::new();
    for entry in fs::read_dir("tests/fixtures/syntax").or_fail()? {
        let path = entry.or_fail()?.path();
        let text = Str::from_utf8(fs::read(&path).or_fail()?).or_fail()?;
        found.push((Str::from(path.to_str().or_fail()?), text));
    }
    found.sort();
    Ok(found)
}

fn fuzz_fixtures(steps: &Sender<Step>) -> Result<Vec<Str>> {
    let fixtures = fixtures()?;
    let rules = SettingsRepo::rules().or_fail()?;
    let lint = lint(1, Set::new(), Some(grade_rules(&rules)?))?;
    let each = config()
        .cases
        .div_ceil(u32::try_from(fixtures.len()).or_fail()?)
        .max(2);
    let mut failed = Vec::new();
    for (path, original) in &fixtures {
        let file = FilePath::from(path.as_ref());
        let run = TestRunner::new(Cases {
            cases: each,
            ..config()
        })
        .run(&edits(fixtures.len()), |edits| {
            let text = mutate(original, edits, &fixtures).or_fail()?;
            let mut case = StrBuf::new();
            write!(case, "{path}\n{text}").or_fail()?;
            steps.send(Step::Case(case.take())).or_fail()?;
            let spans = lint.parsers.spans(&file, &text, &lint.rules.syntax);
            for span in &spans {
                verify_that!(span.start < span.end || text.is_empty(), eq(true))?;
                verify_that!(text.get(span.start..span.end), some(anything()))?;
            }
            for pair in spans.windows(2) {
                if let [before, after] = pair {
                    verify_that!(before.end, le(after.start))?;
                }
            }
            grades_ok(lint.check(FilePath::from(path.as_ref()), &text).hits)?;
            Ok(())
        });
        if let Err(error) = run {
            let mut message = StrBuf::new();
            write!(message, "{path}: {error}").or_fail()?;
            failed.push(message.take());
        }
    }
    Ok(failed)
}

fn grade_rules(rules: &Rules) -> Result<GradeRules> {
    Ok(GradeRules {
        include: Traversal::new(&rules.files, &[Str::from("*.md")], &[]).or_fail()?,
        max_file_bytes: usize::MAX,
        max_grade: Num::from(0),
        max_negative_words: usize::MAX,
        max_words: usize::MAX,
        skip_sentences_shorter_than: 1,
        formulas_over_grade: 0,
    })
}

fn grades_ok(hits: Vec<Hit<'_>>) -> Result<()> {
    for found in hits {
        if let Problem::Grade {
            mean,
            over,
            formulas,
            limit,
            sentence,
        } = found.problem
        {
            verify_that!(mean.0.is_finite(), eq(true))?;
            verify_that!(limit.0.is_finite(), eq(true))?;
            verify_that!(over, le(formulas))?;
            verify_that!(sentence.is_empty(), eq(false))?;
        }
    }
    Ok(())
}

fn int(value: usize) -> Option<Value> {
    i64::try_from(value).ok().map(Value::Integer)
}

fn joined<Part>(parts: &[Part], sep: &str) -> Str
where
    Part: AsRef<str>,
{
    let mut text = StrBuf::new();
    for (at, part) in parts.iter().enumerate() {
        if at > 0 {
            text.push_str(sep);
        }
        text.push_str(part.as_ref());
    }
    text.take()
}

fn layered(text: &str) -> AppError<Config> {
    let (config, _) = Deserialization::layered(
        SettingsRepo::defaults(),
        Source {
            path: FilePath::from("jargonlint.toml"),
            text: Str::from(text),
        },
    )?;
    ConfigCheck::run(&config)?;
    Ok(config)
}

fn line() -> BoxedStrategy<Str> {
    vec(tricky_char(), 0..40_usize)
        .prop_map(|chars| {
            let mut text = StrBuf::new();
            for ch in chars {
                text.push(ch);
            }
            text.take()
        })
        .boxed()
}

fn lint(
    skip_words_shorter_than: usize,
    words: Set<Str>,
    grade_rules: Option<GradeRules>,
) -> Result<Lint> {
    Ok(Lint {
        dictionary: SyllableRepo::dictionary(),
        skip_words_shorter_than,
        skip_words_longer_than: 30,
        grade_rules,
        parsers: Parsers::new(SettingsRepo::parsers()),
        rules: SettingsRepo::rules().or_fail()?,
        cut_quotes_longer_than: 60,
        symbols: Set::new(),
        syntax: layered("").or_fail()?.syntax,
        words,
    })
}

fn lookup<'table>(table: &'table Table, path: &str) -> Option<&'table Value> {
    match path.split_once('.') {
        Some((head, rest)) => match table.get(head) {
            Some(Value::Table(below)) => lookup(below, rest),
            _ => None,
        },
        None => table.get(path),
    }
}

fn markdown() -> BoxedStrategy<Vec<Str>> {
    let token = select(TOKENS.as_slice());
    vec(
        vec(token, 0..6_usize).prop_map(|tokens| joined(&tokens, "")),
        0..12_usize,
    )
    .boxed()
}

fn multi_line() -> BoxedStrategy<Str> {
    prop_oneof![
        vec(line(), 0..6_usize).prop_map(|lines| joined(&lines, "\n")),
        vec("\\PC{0,30}", 0..6_usize).prop_map(|lines| joined(&lines, "\n")),
        markdown().prop_map(|lines| joined(&lines, "\n")),
        markdown().prop_map(|lines| joined(&lines, "\r\n")),
    ]
    .boxed()
}

fn mutate(text: &str, edits: Vec<Edit>, fixtures: &[(Str, Str)]) -> Option<Str> {
    let mut text = Str::from(text);
    for edit in edits {
        let mut out = StrBuf::new();
        match edit {
            Edit::Cut(at) => out.push_str(text.get(..snap(&text, at))?),
            Edit::Delete(start, end) => {
                let (start, end) = range(&text, start, end);
                out.push_str(text.get(..start)?);
                out.push_str(text.get(end..)?);
            }
            Edit::Insert(at, token) => {
                let at = snap(&text, at);
                out.push_str(text.get(..at)?);
                out.push_str(token);
                out.push_str(text.get(at..)?);
            }
            Edit::Repeat(start, end, times) => {
                let (start, end) = range(&text, start, end);
                out.push_str(text.get(..start)?);
                for _ in 0..times {
                    out.push_str(text.get(start..end)?);
                }
                out.push_str(text.get(end..)?);
            }
            Edit::Splice(at, from, start, end) => {
                let (_, other) = fixtures.get(from)?;
                let (start, end) = range(other, start, end);
                let at = snap(&text, at);
                out.push_str(text.get(..at)?);
                out.push_str(other.get(start..end)?);
                out.push_str(text.get(at..)?);
            }
        }
        text = out.take();
    }
    Some(text)
}

fn put(table: &mut Table, path: &str, value: Value) {
    match path.split_once('.') {
        Some((head, rest)) => {
            let below = table
                .entry(head)
                .or_insert_with(|| Value::Table(Table::new()));
            if let Value::Table(below) = below {
                put(below, rest, value);
            }
        }
        None => table.extend([(path.into(), value)]),
    }
}

fn range(text: &str, start: usize, end: usize) -> (usize, usize) {
    let (start, end) = (snap(text, start), snap(text, end));
    (start.min(end), start.max(end))
}

fn snap(text: &str, at: usize) -> usize {
    text.floor_char_boundary(at.wrapping_rem(text.len().saturating_add(1)))
}

fn split_at(before: char, ch: char, next: Option<char>) -> bool {
    (before.is_lowercase() && ch.is_uppercase())
        || (before.is_uppercase() && ch.is_uppercase() && next.is_some_and(char::is_lowercase))
}

fn spoil() -> BoxedStrategy<Spoil> {
    prop_oneof![
        Just(("wrods", Value::Array(Vec::new()))),
        Just(("readability.formulas_over_grade", Value::from("3"))),
        Just(("output.cut_quotes_longer_than", Value::Table(Table::new()))),
        (
            select(
                [
                    "readability.max_grade",
                    "rules.rounding_scale",
                    "rules.formulas.smog_sample"
                ]
                .as_slice()
            ),
            select([f64::NAN, f64::INFINITY, f64::NEG_INFINITY].as_slice()),
        )
            .prop_map(|(path, value)| (path, Value::Float(value))),
    ]
    .boxed()
}

fn take(current: &mut StrBuf, start: usize, found: &mut Vec<(usize, Str)>) {
    if !current.is_empty() {
        found.push((start, Str::lowercase(current.as_str())));
        current.clear();
    }
}

fn text_lines() -> BoxedStrategy<Vec<Str>> {
    let word = "[a-z]{1,8}[.?!]?";
    vec(
        vec(word, 0..8_usize).prop_map(|words| joined(&words, " ")),
        0..10_usize,
    )
    .boxed()
}

fn tricky_char() -> BoxedStrategy<char> {
    prop_oneof![
        8_u32 => select(CHARS.as_slice()),
        1_u32 => any::<char>().prop_filter("one line", |ch| !matches!(ch, '\n' | '\r')),
        1_u32 => Just('\u{1c5}'),
    ]
    .boxed()
}

fn user_config() -> BoxedStrategy<(Vec<Pick>, Option<Spoil>)> {
    let picks: Vec<BoxedStrategy<Option<Pick>>> = fields()
        .into_iter()
        .map(|(path, good, bad, _)| {
            prop_oneof![
                Just(None),
                good.prop_map(move |value| Some((path, true, value))),
                bad.prop_map(move |value| Some((path, false, value))),
            ]
            .boxed()
        })
        .collect();
    (picks, weighted(0.4_f64, spoil()))
        .prop_map(|(picks, spoil)| (picks.into_iter().flatten().collect(), spoil))
        .boxed()
}

fn written(set: Vec<Pick>, spoil: Option<Spoil>) -> Result<(Str, Table)> {
    let mut table = Table::new();
    for (path, _, value) in set {
        put(&mut table, path, value);
    }
    if let Some((path, value)) = spoil {
        put(&mut table, path, value);
    }
    Ok((
        Str::from(toml::to_string(&table).or_fail()?.as_str()),
        table,
    ))
}

#[gtest]
fn split_words_are_lowercase() -> Result<()> {
    let lint = lint(4, Set::from([Str::from("parse")]), None)?;
    verify_that!(
        checked(&lint, "parseHTTPServer XMLHttpRequest"),
        eq(&vec![
            (6, Str::from("http")),
            (10, Str::from("server")),
            (20, Str::from("http")),
            (24, Str::from("request")),
        ])
    )
}

#[gtest]
fn titlecase_letter_hit_is_lowercase() -> Result<()> {
    let lint = lint(1, Set::new(), None)?;
    verify_that!(
        checked(&lint, "a\u{1c5}"),
        eq(&vec![(1, Str::from("a\u{1c6}"))])
    )
}

#[gtest]
fn words_match_the_hand_split() -> Result<()> {
    let rules = SettingsRepo::rules().or_fail()?;
    let lint = lint(1, Set::new(), None)?;
    TestRunner::new(config())
        .run(&line(), |text| {
            if text.chars().any(|ch| {
                ch.is_alphabetic() != rules.text.word.is_match(ch.encode_utf8(&mut [0_u8; 4]))
            }) {
                return Err(TestCaseError::reject(
                    "std and regex disagree on Unicode version",
                ));
            }
            let mut hand = expected(&text, &rules);
            hand.sort();
            let mut found = checked(&lint, &text);
            found.sort();
            verify_that!(found, eq(&hand))?;
            Ok(())
        })
        .or_fail()
}

#[gtest]
fn words_never_hold_a_split_point() -> Result<()> {
    let rules = SettingsRepo::rules().or_fail()?;
    TestRunner::new(config())
        .run(&line(), |text| {
            for (_, piece) in Tokenization::words(&rules.text, &text) {
                let chars: Vec<char> = piece.chars().collect();
                let split = chars.windows(2).enumerate().any(|(at, pair)| {
                    let next = chars.get(at + 2).copied();
                    matches!(pair, [before, ch] if split_at(*before, *ch, next))
                });
                verify_that!(split, eq(false))?;
            }
            Ok(())
        })
        .or_fail()
}

#[gtest]
fn words_are_ordered_slices_at_their_columns() -> Result<()> {
    let rules = SettingsRepo::rules().or_fail()?;
    let first = rules.text.first_col;
    TestRunner::new(config())
        .run(&line(), |text| {
            let mut end = first;
            for (col, piece) in Tokenization::words(&rules.text, &text) {
                let size = piece.chars().count();
                verify_that!(size, gt(0))?;
                verify_that!(col, ge(end))?;
                let mut slice = StrBuf::new();
                text.chars()
                    .skip(col - first)
                    .take(size)
                    .for_each(|ch| slice.push(ch));
                verify_that!(slice.as_str(), eq(piece))?;
                end = col + size;
            }
            Ok(())
        })
        .or_fail()
}

#[gtest]
fn check_never_panics_and_grades_are_finite() -> Result<()> {
    let rules = SettingsRepo::rules().or_fail()?;
    let lint = lint(1, Set::new(), Some(grade_rules(&rules)?))?;
    TestRunner::new(config())
        .run(&multi_line(), |text| {
            grades_ok(lint.check(FilePath::from("a.md"), &text).hits)?;
            Ok(())
        })
        .or_fail()
}

#[gtest]
fn check_finds_lines_in_range() -> Result<()> {
    let rules = SettingsRepo::rules().or_fail()?;
    let first = rules.text.first_line;
    let lint = lint(1, Set::new(), Some(grade_rules(&rules)?))?;
    TestRunner::new(config())
        .run(&multi_line(), |text| {
            let count = text.lines().count();
            for found in lint.check(FilePath::from("a.md"), &text).hits {
                verify_that!(found.line, ge(first))?;
                verify_that!(found.line, lt(first + count))?;
            }
            Ok(())
        })
        .or_fail()
}

#[gtest]
fn check_reports_stable_lowercase_words_of_min_length() -> Result<()> {
    let lints = (0..8_usize)
        .map(|min| {
            let mut lint = lint(min, Set::new(), None)?;
            lint.skip_words_longer_than = min + 3;
            Ok(lint)
        })
        .collect::<Result<Vec<Lint>>>()?;
    TestRunner::new(config())
        .run(&(multi_line(), 0..lints.len()), |(text, at)| {
            let lint = lints.get(at).or_fail()?;
            for found in lint.check(FilePath::from("a.txt"), &text).hits {
                if let Problem::UnknownWord {
                    word,
                    kind: _unused,
                } = found.problem
                {
                    verify_that!(Str::lowercase(&word), eq(&word))?;
                    verify_that!(word.chars().count(), ge(lint.skip_words_shorter_than))?;
                    verify_that!(word.chars().count(), le(lint.skip_words_longer_than))?;
                }
            }
            Ok(())
        })
        .or_fail()
}

#[gtest]
fn check_reports_each_word_as_its_lowercase() -> Result<()> {
    let rules = SettingsRepo::rules().or_fail()?;
    let lint = lint(1, Set::new(), None)?;
    TestRunner::new(config())
        .run(&multi_line(), |text| {
            let mut want: Vec<Str> = text
                .lines()
                .flat_map(|row| Tokenization::words(&rules.text, row))
                .map(|(_, piece)| Str::lowercase(piece))
                .collect();
            want.sort();
            let mut found: Vec<Str> = checked(&lint, &text)
                .into_iter()
                .map(|(_, word)| word)
                .collect();
            found.sort();
            verify_that!(found, eq(&want))?;
            Ok(())
        })
        .or_fail()
}

#[gtest]
fn check_reports_each_non_ascii_symbol_once() -> Result<()> {
    let rules = SettingsRepo::rules().or_fail()?;
    let lint = lint(1, Set::new(), None)?;
    TestRunner::new(config())
        .run(&multi_line(), |text| {
            let mut want = Vec::new();
            for (row, number) in text.lines().zip(rules.text.first_line..) {
                for (ch, col) in row.chars().zip(rules.text.first_col..) {
                    if !ch.is_ascii() {
                        want.push((number, col, ch));
                    }
                }
            }
            let found: Vec<(usize, usize, char)> = lint
                .check(FilePath::from("a.txt"), &text)
                .hits
                .into_iter()
                .filter_map(|found| {
                    if let Problem::Symbol(ch) = found.problem {
                        Some((found.line, found.col, ch))
                    } else {
                        None
                    }
                })
                .collect();
            verify_that!(found, eq(&want))?;
            Ok(())
        })
        .or_fail()
}

#[gtest]
fn sentences_are_trimmed_and_in_line_order() -> Result<()> {
    let rules = SettingsRepo::rules().or_fail()?;
    let first = rules.text.first_line;
    TestRunner::new(config())
        .run(&multi_line(), |text| {
            let count = text.split(rules.text.newline).count();
            let mut last = first;
            for sentence in Tokenization::sentences(&text, &rules.text) {
                verify_that!(sentence.text.as_ref(), eq(sentence.text.trim()))?;
                verify_that!(sentence.text.chars().any(char::is_alphabetic), eq(true))?;
                verify_that!(sentence.line, ge(last))?;
                verify_that!(sentence.line, lt(first + count))?;
                last = sentence.line;
            }
            Ok(())
        })
        .or_fail()
}

#[gtest]
fn sentences_keep_plain_words() -> Result<()> {
    let rules = SettingsRepo::rules().or_fail()?;
    TestRunner::new(config())
        .run(&text_lines(), |lines| {
            let text = joined(&lines, "\n");
            let sentences = Tokenization::sentences(&text, &rules.text);
            let found: Vec<&str> = sentences
                .iter()
                .flat_map(|sentence| sentence.text.split_whitespace())
                .collect();
            let want: Vec<&str> = text.split_whitespace().collect();
            verify_that!(found, eq(&want))?;
            Ok(())
        })
        .or_fail()
}

#[gtest]
fn sentences_are_the_same_for_crlf_and_lf() -> Result<()> {
    let rules = SettingsRepo::rules().or_fail()?;
    TestRunner::new(config())
        .run(&markdown(), |lines| {
            let lf = Tokenization::sentences(&joined(&lines, "\n"), &rules.text);
            let crlf = Tokenization::sentences(&joined(&lines, "\r\n"), &rules.text);
            verify_that!(crlf, eq(&lf))?;
            Ok(())
        })
        .or_fail()
}

#[gtest]
fn strip_keeps_the_line_count() -> Result<()> {
    let rules = SettingsRepo::rules().or_fail()?;
    let text_rules = &rules.text;
    TestRunner::new(config())
        .run(&multi_line(), |text| {
            let lines = text.matches(text_rules.newline).count();
            for pattern in text_rules.hide.iter().chain(&text_rules.markup) {
                let kept = pattern.strip(&text, text_rules);
                verify_that!(kept.matches(text_rules.newline).count(), eq(lines))?;
            }
            Ok(())
        })
        .or_fail()
}

#[gtest]
fn grades_are_five_finite_numbers() -> Result<()> {
    let rules = SettingsRepo::rules().or_fail()?;
    TestRunner::new(config())
        .run(&line(), |text| {
            let grades = ReadingLevel::grades(&text, SyllableRepo::dictionary(), &rules);
            verify_that!(grades.len(), eq(5))?;
            verify_that!(grades.iter().all(|grade| grade.0.is_finite()), eq(true))?;
            Ok(())
        })
        .or_fail()
}

#[gtest]
fn syllables_stay_between_least_and_letters() -> Result<()> {
    let rules = SettingsRepo::rules().or_fail()?;
    let least = rules.syllables.min_per_word;
    TestRunner::new(config())
        .run(&prop_oneof!["[a-z]{1,20}", "zq[a-z]{0,18}"], |word| {
            let count =
                ReadingLevel::syllables(&word, SyllableRepo::dictionary(), &rules.syllables);
            verify_that!(count, ge(least))?;
            if word.starts_with("zq") {
                verify_that!(count, le(least.max(word.len())))?;
            }
            Ok(())
        })
        .or_fail()
}

#[gtest]
fn lowercase_matches_char_lowercase() -> Result<()> {
    TestRunner::new(config())
        .run(&line(), |text| {
            let mut want = StrBuf::new();
            text.chars()
                .flat_map(char::to_lowercase)
                .for_each(|ch| want.push(ch));
            verify_that!(Str::lowercase(&text).as_ref(), eq(want.as_str()))?;
            Ok(())
        })
        .or_fail()
}

#[gtest]
fn snippet_cuts_long_text_only() -> Result<()> {
    TestRunner::new(config())
        .run(&(line(), 0..50_usize), |(text, chars)| {
            let cut = Str::snippet(&text, chars, '~');
            let mut head = StrBuf::new();
            text.chars().take(chars).for_each(|ch| head.push(ch));
            if text.chars().count() > chars {
                head.push('~');
            }
            verify_that!(cut.as_ref(), eq(head.as_str()))?;
            Ok(())
        })
        .or_fail()
}

#[gtest]
fn config_never_panics_and_fails_only_as_config_or_invalid() -> Result<()> {
    let text = prop_oneof![
        user_config().prop_map(|(set, spoil)| written(set, spoil).map(|(text, _)| text)),
        "\\PC*".prop_map(|text| Ok(Str::from(text.as_str()))),
    ];
    TestRunner::new(few())
        .run(&text, |text| {
            let kind = match layered(&text?) {
                Ok(_) => "ok",
                Err(RunError::Config {
                    path: _path,
                    source: _source,
                }) => "config",
                Err(RunError::Invalid { source: _source }) => "invalid",
                Err(RunError::ExitFailed {
                    path: _path,
                    code: _code,
                }) => "exit",
                Err(_) => "other",
            };
            verify_that!(kind, not(eq("other")))?;
            Ok(())
        })
        .or_fail()
}

#[gtest]
fn config_values_are_kept_or_named() -> Result<()> {
    let fields = fields();
    TestRunner::new(few())
        .run(&user_config(), |(set, _)| {
            let mut bad: Vec<&str> = set
                .iter()
                .filter(|(_, good, _)| !good)
                .map(|(path, _, _)| *path)
                .collect();
            let (text, table) = written(set, None)?;
            match layered(&text) {
                Ok(merged) => {
                    verify_that!(bad.is_empty(), eq(true))?;
                    for (path, _, _, read) in &fields {
                        if let Some(value) = lookup(&table, path) {
                            verify_that!(read(&merged), some(eq(value)))?;
                        }
                    }
                }
                Err(RunError::Invalid { source }) => {
                    let mut report = StrBuf::new();
                    write!(report, "{}", source.0).or_fail()?;
                    let mut named: Vec<&str> = report
                        .as_str()
                        .lines()
                        .filter_map(|line| line.split_once(": ").map(|(path, _)| path))
                        .collect();
                    named.sort_unstable();
                    bad.sort_unstable();
                    verify_that!(named, eq(&bad))?;
                }
                Err(other) => {
                    verify_that!(Some(other), none())?;
                }
            }
            Ok(())
        })
        .or_fail()
}

#[gtest]
fn spoiled_config_is_a_parse_error() -> Result<()> {
    TestRunner::new(few())
        .run(&(user_config(), spoil()), |((set, _), spoil)| {
            let (text, _) = written(set, Some(spoil))?;
            let parse = matches!(
                layered(&text),
                Err(RunError::Config {
                    path: _path,
                    source: _source
                })
            );
            verify_that!(parse, eq(true))?;
            Ok(())
        })
        .or_fail()
}

#[gtest]
fn valid_config_lints_without_panics_or_bad_grades() -> Result<()> {
    TestRunner::new(few())
        .run(&(user_config(), markdown()), |((set, _), lines)| {
            let good = set.into_iter().filter(|(_, good, _)| *good).collect();
            let (text, _) = written(good, None)?;
            let merged = layered(&text).or_fail()?;
            let rules = merged.rules;
            let readability = merged.readability;
            let lint = Lint {
                dictionary: SyllableRepo::dictionary(),
                skip_words_shorter_than: merged.words.skip_shorter_than,
                skip_words_longer_than: merged.words.skip_longer_than,
                grade_rules: Some(GradeRules {
                    include: Traversal::new(&rules.files, &[Str::from("*.md")], &[]).or_fail()?,
                    max_file_bytes: readability.max_file_bytes,
                    max_grade: readability.max_grade,
                    max_negative_words: readability.max_negative_words,
                    max_words: readability.max_words,
                    skip_sentences_shorter_than: readability.skip_sentences_shorter_than,
                    formulas_over_grade: readability.formulas_over_grade,
                }),
                parsers: Parsers::new(SettingsRepo::parsers()),
                rules,
                cut_quotes_longer_than: merged.output.cut_quotes_longer_than,
                symbols: Set::new(),
                syntax: merged.syntax,
                words: Set::new(),
            };
            grades_ok(
                lint.check(FilePath::from("a.md"), &joined(&lines, "\n"))
                    .hits,
            )?;
            Ok(())
        })
        .or_fail()
}

#[gtest]
fn parser_spans_hold_for_mutated_fixtures() -> Result<()> {
    let (steps, watch) = mpsc::channel();
    let _worker = thread::spawn(move || {
        let _sent = steps.send(Step::Done(fuzz_fixtures(&steps)));
    });
    let mut last = Str::from("setup");
    loop {
        match watch.recv_timeout(Duration::from_secs(30)) {
            Ok(Step::Case(case)) => last = case,
            Ok(Step::Done(failed)) => return verify_that!(failed?, is_empty()),
            Err(error) => return Err((error, last)).or_fail(),
        }
    }
}
