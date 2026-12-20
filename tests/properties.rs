pub mod agreement;

use core::cmp::Reverse;
use core::fmt::{Display, Write as _};
use core::slice;
use core::time::Duration;
use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::RwLock;
use std::sync::mpsc::{self, Sender};
use std::thread;
use std::time::Instant;
use std::{env, fs};

use googletest::prelude::*;
use jargonlint::{
    AppError, Casing, CommentForm, CommentKind, CommentPlace, Config, ConfigCheck, Cut,
    Deserialization, FilePath, FileRepo, Format, GradeRuleSet, Hit, Input, Lexeme, Lexer, Lint,
    LintController, LintRequest, LintResponse, LintService, Memo, NameCase, NameRule, Naming, Num,
    OverrideSet, ParseService, ParserRepo, Parsing, PathConfig, Pattern, PickTree, PosLookup,
    PosRepo, Problem, ProblemText, ReadingLevel, RunError, RunFault, Set, SettingsRepo, Source,
    Span, Str, StrBuf, Strip, StripService, StripTarget, SyllableRepo, Tokenization,
    WordTreeLookup, WordTreeRepo,
};
use proptest::collection::vec;
use proptest::option::weighted;
use proptest::prelude::{BoxedStrategy, Just, Strategy as _, any, prop_oneof};
use proptest::sample::select;
use proptest::test_runner::{Config as Cases, TestCaseError, TestCaseResult, TestRunner};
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
const EMPTY_STARTS: [&str; 6] = ["", "\\b", "\\B", "(?m)^", "(?m)$", "(?:)"];
const ESCAPES: [&str; 11] = [
    "\\n", "\\t", "\\\"", "\\u", "&amp;", "%s", "{0}", "${", "{{", "</", "://",
];
const KINDS: [&str; 6] = ["comment", "name", "none", "string", "text", "quoted"];
const LONG_SENTENCE: usize = 60;
const NAME_CHARS: [char; 20] = [
    'a', 'B', 'z', 'Z', '0', '9', '-', '_', '.', '\u{e9}', '\u{c9}', '\u{df}', '\u{1c5}',
    '\u{301}', '\u{436}', '\u{416}', '\u{7528}', 'v', 'I', 'P',
];

const NAME_HEADS: [char; 8] = ['a', 'k', 'z', '\u{e9}', '\u{f6}', '\u{436}', '\u{3bb}', 'v'];

const NAME_TAILS: [char; 10] = [
    'a', 'k', 'z', '\u{e9}', '\u{f6}', '\u{436}', '\u{3bb}', '0', '9', '\u{301}',
];

const OVER_TIMES: usize = 10;
const PATTERNS: [&str; 22] = [
    "",
    ".*",
    "(?s).*",
    "\\b",
    "(?m)^",
    "(?m)$",
    "x*",
    "a",
    "(",
    "[",
    "\\",
    "$1",
    "${9}",
    "(a)(b)(c)",
    "\"",
    "'",
    "\n",
    "\u{1f600}",
    "Comment",
    "Identifier",
    "Keyword",
    "Nope",
];
const PIECES: [&str; 22] = [
    "//", "///", "//!", "/*", "/**", "*/", "#", "--", "---", "-- |", "{-", "-}", "(*", "*)", ";",
    "<!--", "-->", " ", "\t", "\n", "\r\n", "x",
];
const REGION_KEYS: [&str; 16] = [
    "close",
    "embed",
    "escape",
    "escapes",
    "follow",
    "groups",
    "hole",
    "holes",
    "indent",
    "interpolate",
    "line",
    "nest",
    "open",
    "scope",
    "token",
    "words",
];
const REPORT_TOP: usize = 20;
const RUN_MIN_BYTES: usize = 1024;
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
const TOP_KEYS: [&str; 7] = [
    "braces",
    "identifier",
    "keyword",
    "keywords",
    "member",
    "require",
    "word",
];

const WORDS: [&str; 16] = [
    "cat",
    "sat",
    "mat",
    "tree",
    "quickly",
    "available",
    "never",
    "not",
    "dictionary",
    "folder",
    "administration",
    "allocation",
    "dog",
    "ran",
    "home",
    "day",
];
const WORD_BREAKS: [&str; 5] = [" ", ", ", ". ", "? ", "! "];
#[derive(Debug)]
enum Change {
    Borrow(usize, usize, usize),
    Drop(usize),
    Kind(usize, &'static str),
    Region(usize, &'static str, Value),
    Top(&'static str, Value),
}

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

#[derive(Debug, Default)]
struct Sample {
    escapes: Vec<Str>,
    failed: Vec<Str>,
    kinds: HashMap<Str, (usize, usize, usize, usize)>,
    limit: u64,
    long: Vec<(usize, Str)>,
    long_runs: Vec<(usize, Str)>,
}

type Spoil = (&'static str, Value);

#[derive(Debug)]
enum Step {
    Case(Str),
    Done(Result<Vec<Str>>),
}

fn any_path() -> BoxedStrategy<FilePath> {
    let part = vec(select(['a', 'b', '.', '-', ' ', '\u{e9}'].as_slice()), 1..4)
        .prop_filter("no . or .. parts", |chars| {
            chars.iter().any(|ch| *ch != '.')
        });
    vec(part, 1..4)
        .prop_map(|parts| {
            let mut path = StrBuf::new();
            for (index, chars) in parts.iter().enumerate() {
                if index > 0 {
                    path.push('/');
                }
                for ch in chars {
                    path.push(*ch);
                }
            }
            FilePath::from(path.as_str())
        })
        .boxed()
}

fn apply(table: &mut Table, change: Change) -> Result<()> {
    match change {
        Change::Borrow(at, from, index) => {
            let &(_name, text) = SettingsRepo::parsers().get(from).or_fail()?;
            let mut other: Table = toml::from_str(text).or_fail()?;
            let borrowed = regions(&mut other).and_then(|list| {
                let picked = index.checked_rem(list.len())?;
                Some(list.remove(picked))
            });
            if let (Some(region), Some(list)) = (borrowed, regions(table))
                && let Some(picked) = at.checked_rem(list.len() + 1)
            {
                list.insert(picked, region);
            }
        }
        Change::Drop(at) => {
            if let Some(list) = regions(table)
                && let Some(picked) = at.checked_rem(list.len())
            {
                let _gone = list.remove(picked);
            }
        }
        Change::Kind(at, kind) => {
            if let Some(Value::Table(tokens)) = table.get_mut("tokens")
                && let Some(picked) = at.checked_rem(tokens.len())
                && let Some((_name, slot)) = tokens.iter_mut().nth(picked)
            {
                *slot = Value::from(kind);
            }
        }
        Change::Region(at, key, value) => {
            if let Some(list) = regions(table)
                && let Some(picked) = at.checked_rem(list.len())
                && let Some(Value::Table(region)) = list.get_mut(picked)
            {
                region.extend([(key.into(), value)]);
            }
        }
        Change::Top(key, value) => {
            table.extend([(key.into(), value)]);
        }
    }
    Ok(())
}

fn builtin(language: &str) -> Result<Table> {
    let &(_name, text) = SettingsRepo::parsers()
        .iter()
        .find(|&&(name, _text)| name == language)
        .or_fail()?;
    toml::from_str(text).or_fail()
}

fn builtins() -> Result<Vec<(Str, Table)>> {
    SettingsRepo::parsers()
        .iter()
        .map(|&(name, text)| Ok((Str::from(name), toml::from_str(text).or_fail()?)))
        .collect()
}

fn change(builtins: &[(Str, Table)]) -> BoxedStrategy<Change> {
    prop_oneof![
        1_u32 => (any::<usize>(), 0..builtins.len(), any::<usize>())
            .prop_map(|(at, from, index)| Change::Borrow(at, from, index)),
        1_u32 => any::<usize>().prop_map(Change::Drop),
        1_u32 => (any::<usize>(), select(KINDS.as_slice()))
            .prop_map(|(at, kind)| Change::Kind(at, kind)),
        4_u32 => (any::<usize>(), select(REGION_KEYS.as_slice()), picked(builtins))
            .prop_map(|(at, key, value)| Change::Region(at, key, value)),
        1_u32 => (select(TOP_KEYS.as_slice()), picked(builtins))
            .prop_map(|(key, value)| Change::Top(key, value)),
    ]
    .boxed()
}

fn chars(list: &[char]) -> Value {
    Value::Array(
        list.iter()
            .map(|ch| Value::from(&*ch.encode_utf8(&mut [0_u8; 4])))
            .collect(),
    )
}

fn checked(lint: &Lint, lexers: &Memo<Lexer>, text: &str) -> Result<Vec<(usize, Str)>> {
    Ok(hits(lint, lexers, "a.txt", text)?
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
        .collect())
}

fn clash_lines(naming: &Naming<'_>, found: &[(FilePath, bool)]) -> Result<Vec<Str>> {
    let mut lines = Vec::with_capacity(usize::MIN);
    let keys = found
        .iter()
        .map(|(path, _folder)| naming.key(path))
        .collect();
    for (index, problem) in Naming::clashes(keys) {
        let (path, _folder) = found.get(index).or_fail()?;
        let mut line = StrBuf::new();
        write!(line, "{path} {}", ProblemText(&problem)).or_fail()?;
        lines.push(line.take());
    }
    lines.sort();
    Ok(lines)
}

fn code_tokens(
    lexers: &Memo<Lexer>,
    language: &str,
    text: &str,
    config: &Config,
    depth: usize,
    found: &mut Vec<Str>,
) -> Result<()> {
    let Some(lexer) = ParserRepo::fetch(lexers, language, &config.syntax).or_fail()? else {
        return Ok(());
    };
    let lexemes = Parsing::lex(lexer, text, &config.syntax);
    let mut inside = vec![false; text.len()];
    let mut embeds = Vec::with_capacity(usize::MIN);
    for lexeme in &lexemes {
        if let Lexeme::Embed {
            start,
            end,
            holes,
            language: inner,
            token: _token,
        } = lexeme
        {
            let mut part = StrBuf::new();
            let mut from = *start;
            for &(hole_start, hole_end) in holes.iter().chain([&(*end, *end)]) {
                part.push_str(text.get(from..hole_start).or_fail()?);
                inside.get_mut(from..hole_start).or_fail()?.fill(true);
                from = from.max(hole_end);
            }
            embeds.push((Str::from(inner.as_ref()), part.take()));
        }
        if let &Lexeme::Token { start, end, index } = lexeme
            && config
                .comments
                .tokens
                .contains_key(lexer.tokens.get(index).or_fail()?)
        {
            inside.get_mut(start..end).or_fail()?.fill(true);
        }
    }
    for lexeme in lexemes {
        let Lexeme::Token { start, end, index } = lexeme else {
            continue;
        };
        let name = lexer.tokens.get(index).or_fail()?;
        if config.comments.tokens.contains_key(name) {
            continue;
        }
        let mut part = StrBuf::new();
        for (at, ch) in text.get(start..end).or_fail()?.char_indices() {
            if !*inside.get(start + at).or_fail()? {
                part.push(ch);
            }
        }
        let part = joined(
            &part
                .as_str()
                .split_whitespace()
                .map(Str::from)
                .collect::<Vec<_>>(),
            " ",
        );
        if !part.is_empty() {
            found.push(part);
        }
    }
    if let Some(next) = depth.checked_sub(1) {
        for (inner, part) in embeds {
            code_tokens(lexers, &inner, &part, config, next, found)?;
        }
    }
    Ok(())
}

fn coded() -> Result<Vec<(Str, Str, Str)>> {
    let defaults = SettingsRepo::config().or_fail()?;
    let mut coded = Vec::with_capacity(usize::MIN);
    for (path, text) in fixtures()? {
        if let Some(language) =
            Parsing::language(&FilePath::from(path.as_ref()), "", &defaults.syntax)
                .map_err(RunFault)?
        {
            let language = Str::from(language);
            coded.push((path, text, language));
        }
    }
    Ok(coded)
}

fn config() -> Cases {
    let base = Cases::default();
    Cases {
        failure_persistence: None,
        max_global_rejects: base.max_global_rejects.saturating_add(base.cases),
        max_local_rejects: base.max_local_rejects.saturating_add(base.cases),
        ..base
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

fn expected(line: &str, config: &Config) -> Vec<(usize, Str)> {
    let text = &config.words;
    let mut found = Vec::with_capacity(usize::MIN);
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

fn failures(error: Option<impl Display>) -> Result<Vec<Str>> {
    let mut failed = Vec::with_capacity(usize::MIN);
    if let Some(error) = error {
        let mut message = StrBuf::new();
        write!(message, "{error}").or_fail()?;
        failed.push(message.take());
    }
    Ok(failed)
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
            "grade.max_words",
            (1..500_i64).prop_map(Value::Integer).boxed(),
            Just(Value::Integer(0)).boxed(),
            |config| int(config.grade.max_words),
        ),
        (
            "grade.max_file_bytes",
            (1..100_000_i64).prop_map(Value::Integer).boxed(),
            Just(Value::Integer(0)).boxed(),
            |config| int(config.grade.max_file_bytes),
        ),
        (
            "skip.larger_than_bytes",
            (1..100_000_i64).prop_map(Value::Integer).boxed(),
            Just(Value::Integer(0)).boxed(),
            |config| {
                i64::try_from(config.skip.larger_than_bytes)
                    .ok()
                    .map(Value::Integer)
            },
        ),
        (
            "skip.smaller_than_bytes",
            (1..100_000_i64).prop_map(Value::Integer).boxed(),
            Just(Value::Integer(0)).boxed(),
            |config| {
                i64::try_from(config.skip.smaller_than_bytes)
                    .ok()
                    .map(Value::Integer)
            },
        ),
        (
            "grade.formulas_over",
            (1..=5_i64).prop_map(Value::Integer).boxed(),
            prop_oneof![Just(0_i64), 6..i64::MAX]
                .prop_map(Value::Integer)
                .boxed(),
            |config| int(config.grade.formulas_over),
        ),
        (
            "grade.rounding_scale",
            (1.0..1e12_f64).prop_map(Value::Float).boxed(),
            prop_oneof![Just(0.0_f64), Just(-0.0_f64), -1e12..1.0_f64]
                .prop_map(Value::Float)
                .boxed(),
            |config| Some(Value::Float(config.grade.rounding_scale.0)),
        ),
        (
            "formulas.smog_sample",
            prop_oneof![Just(-0.0_f64), 0.0..1e6_f64]
                .prop_map(Value::Float)
                .boxed(),
            (-1e12..-1e-9_f64).prop_map(Value::Float).boxed(),
            |config| Some(Value::Float(config.formulas.smog_sample.0)),
        ),
        (
            "formulas.polysyllable",
            (1..10_i64).prop_map(Value::Integer).boxed(),
            Just(Value::Integer(0)).boxed(),
            |config| int(config.formulas.polysyllable),
        ),
        (
            "syllables.min_per_word",
            (1..5_i64).prop_map(Value::Integer).boxed(),
            Just(Value::Integer(0)).boxed(),
            |config| int(config.syllables.min_per_word),
        ),
        (
            "syllables.vowels",
            vec(select(CHARS.as_slice()), 1..6_usize)
                .prop_map(|list| chars(&list))
                .boxed(),
            Just(Value::Array(Vec::with_capacity(usize::MIN))).boxed(),
            |config| Some(chars(&config.syllables.vowels)),
        ),
        (
            "words.sentence_ends",
            "[.?!;:]{1,3}".prop_map(Value::from).boxed(),
            Just(Value::from("")).boxed(),
            |config| Some(Value::from(config.words.sentence_ends.as_ref())),
        ),
    ]
}

fn fixtures() -> Result<Vec<(Str, Str)>> {
    let mut found = Vec::with_capacity(usize::MIN);
    for (_parser, path) in agreement::fixtures().or_fail()? {
        let text = Str::from_utf8(fs::read(&path).or_fail()?).or_fail()?;
        found.push((Str::from(path.to_str().or_fail()?), text));
    }
    Ok(found)
}

fn fuzz_config(steps: &Sender<Step>) -> Result<Vec<Str>> {
    let mut paths = Vec::with_capacity(usize::MIN);
    leaves(
        &toml::from_str(SettingsRepo::defaults()).or_fail()?,
        "",
        &mut paths,
    )?;
    let builtins = builtins()?;
    for (name, table) in &builtins {
        let mut prefix = StrBuf::new();
        write!(prefix, "syntax.parsers.{name}.").or_fail()?;
        leaves(table, prefix.as_str(), &mut paths)?;
    }
    let coded = coded()?;
    let set = vec((select(paths), picked(&builtins)), 1..4_usize);
    let run = TestRunner::new(config()).run(&(set, 0..coded.len()), |(set, pick)| {
        let mut table = Table::new();
        put(&mut table, "comments.strip", strip_all());
        for (path, value) in set {
            put(&mut table, &path, value);
        }
        let text = Str::from(toml::to_string(&table).or_fail()?.as_str());
        steps.send(Step::Case(Str::from(text.as_ref()))).or_fail()?;
        match layered(&text) {
            Ok(merged) => {
                let (path, source, _language) = coded.get(pick).or_fail()?;
                let lint = merged_lint(merged)?;
                let lexers = Memo::default();
                let checked =
                    LintService::check(&lint, &lexers, FilePath::from(path.as_ref()), source);
                if let Some(found) = named(checked, None)? {
                    grades_ok(found.hits)?;
                }
            }
            Err(error) => {
                let config = matches!(
                    &error,
                    RunError::Config {
                        path: _path,
                        source: _source
                    }
                ) || matches!(&error, RunError::Invalid { source: _source })
                    || matches!(
                        &error,
                        RunError::ExitFailed {
                            path: _path,
                            code: _code
                        }
                    )
                    || name_error(&error);
                verify_that!(config, eq(true))?;
            }
        }
        Ok(())
    });
    failures(run.err())
}

fn fuzz_empty_starts(steps: &Sender<Step>) -> Result<Vec<Str>> {
    let defaults = SettingsRepo::config().or_fail()?;
    let mut changed = layered("").or_fail()?;
    let base = Memo::default();
    let mut failed = Vec::with_capacity(usize::MIN);
    for (path, text, language) in coded()? {
        let file = FilePath::from(path.as_ref());
        let want = ParseService::spans(&base, &file, &text, &defaults.syntax).or_fail()?;
        for open in EMPTY_STARTS {
            let mut case = StrBuf::new();
            write!(case, "{path}: open = {open}").or_fail()?;
            steps.send(Step::Case(case.as_str().into())).or_fail()?;
            let mut table = builtin(&language)?;
            let mut start = Table::new();
            start.extend([("open".into(), Value::from(open))]);
            if let Some(list) = regions(&mut table) {
                list.insert(0, Value::Table(start));
            }
            let lexers = Memo::default();
            overridden(&mut changed, &language, &table)?;
            let got = ParseService::spans(&lexers, &file, &text, &changed.syntax);
            if got.ok().as_ref() != Some(&want) {
                failed.push(case.take());
            }
        }
    }
    Ok(failed)
}

fn fuzz_fixtures(steps: &Sender<Step>) -> Result<Vec<Str>> {
    let fixtures = fixtures()?;
    let defaults = SettingsRepo::config().or_fail()?;
    let lint = lint(1, Set::new(), Some(grade_rules(&defaults)?))?;
    let lexers = Memo::default();
    let each = config()
        .cases
        .div_ceil(u32::try_from(fixtures.len()).or_fail()?)
        .max(2);
    let mut failed = Vec::with_capacity(usize::MIN);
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
            spans_ok(
                &text,
                &ParseService::spans(&lexers, &file, &text, &lint.config.syntax).or_fail()?,
            )?;
            grades_ok(hits(&lint, &lexers, path, &text)?)?;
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

fn fuzz_parsers(steps: &Sender<Step>) -> Result<Vec<Str>> {
    let coded = coded()?;
    let changes = vec(change(&builtins()?), 1..4_usize);
    let state = RwLock::new(layered("").or_fail()?);
    let run = TestRunner::new(config()).run(&(0..coded.len(), changes), |(pick, changes)| {
        let (path, text, language) = coded.get(pick).or_fail()?;
        let mut table = builtin(language)?;
        for change in changes {
            apply(&mut table, change)?;
        }
        let mut case = StrBuf::new();
        write!(case, "{path}\n{}", toml::to_string(&table).or_fail()?).or_fail()?;
        steps.send(Step::Case(case.take())).or_fail()?;
        let mut config = state.try_write().or_fail()?;
        overridden(&mut config, language, &table)?;
        let lexers = Memo::default();
        let spans = ParseService::spans(
            &lexers,
            &FilePath::from(path.as_ref()),
            text,
            &config.syntax,
        );
        drop(config);
        if let Some(found) = named(spans, Some(language))? {
            spans_ok(text, &found)?;
        }
        Ok(())
    });
    failures(run.err())
}

fn fuzz_sample(steps: &Sender<Step>) -> Result<Vec<Str>> {
    let Some(root) = env::var_os("JARGONLINT_REPOS") else {
        return Ok(Vec::with_capacity(usize::MIN));
    };
    let out = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("repos")
        .join(Path::new(&root).file_name().or_fail()?);
    fs::create_dir_all(&out).or_fail()?;
    let (state, lexers) = strip_setup()?;
    let mut sample = Sample {
        limit: layered("").or_fail()?.skip.larger_than_bytes,
        ..Sample::default()
    };
    let mut repos = Vec::with_capacity(usize::MIN);
    for entry in fs::read_dir(&root).or_fail()? {
        repos.push(entry.or_fail()?.path());
    }
    repos.sort();
    for repo in &repos {
        steps
            .send(Step::Case(Str::from(repo.to_str().or_fail()?)))
            .or_fail()?;
        sample_threads(repo, &out, &mut sample)?;
        let mut files = Vec::with_capacity(usize::MIN);
        sample_files(repo, &mut files)?;
        for file in &files {
            sample_file(steps, (&state, &lexers), file, &mut sample)?;
        }
    }
    let mut parsers: Vec<Str> = state
        .try_read()
        .or_fail()?
        .config
        .syntax
        .parsers
        .keys()
        .filter(|parser| !sample.kinds.contains_key(*parser))
        .map(|parser| Str::from(parser.as_ref()))
        .collect();
    parsers.sort();
    let report = sample_report(&mut sample, &parsers)?;
    let mut prefix = StrBuf::new();
    write!(prefix, "{}/", root.to_str().or_fail()?).or_fail()?;
    let mut plain = StrBuf::new();
    for piece in report.split(prefix.as_str()) {
        plain.push_str(piece);
    }
    fs::write(out.join("report.md"), plain.as_str()).or_fail()?;
    Ok(sample.failed)
}

fn fuzz_strip_fixtures(steps: &Sender<Step>) -> Result<Vec<Str>> {
    let fixtures = fixtures()?;
    let coded = coded()?;
    let each = config()
        .cases
        .div_ceil(u32::try_from(coded.len()).or_fail()?)
        .max(2);
    let mut failed = Vec::with_capacity(usize::MIN);
    let (state, lexers) = strip_setup()?;
    for (path, original, _language) in &coded {
        let run = TestRunner::new(Cases {
            cases: each,
            ..config()
        })
        .run(&(edits(fixtures.len()), picks()), |(edits, picks)| {
            let text = mutate(original, edits, &fixtures).or_fail()?;
            strip_ok(steps, (&state, &lexers), (path, &text), picks)
        });
        if let Err(error) = run {
            let mut message = StrBuf::new();
            write!(message, "{path}: {error}").or_fail()?;
            failed.push(message.take());
        }
    }
    Ok(failed)
}

fn fuzz_strip_text(steps: &Sender<Step>) -> Result<Vec<Str>> {
    let coded = coded()?;
    let text = vec(
        prop_oneof![
            3_u32 => select(PIECES.as_slice()).prop_map(Str::from),
            1_u32 => select(STRESS.as_slice()).prop_map(Str::from),
            1_u32 => line(),
            1_u32 => tricky_char().prop_map(|ch| Str::from(&*ch.encode_utf8(&mut [0; 4]))),
        ],
        0..24_usize,
    )
    .prop_map(|parts| joined(&parts, ""));
    let (state, lexers) = strip_setup()?;
    let run =
        TestRunner::new(config()).run(&(0..coded.len(), text, picks()), |(pick, text, picks)| {
            let (path, _original, _language) = coded.get(pick).or_fail()?;
            strip_ok(steps, (&state, &lexers), (path, &text), picks)
        });
    failures(run.err())
}

fn fuzz_text(steps: &Sender<Step>) -> Result<Vec<Str>> {
    let fixtures = fixtures()?;
    let places = text_places(&fixtures)?;
    let picked = vec(
        (select(WORDS.as_slice()), select(WORD_BREAKS.as_slice())),
        1..20_usize,
    );
    let limit = (0..12_usize, 1..30_usize, 0..3_usize, 1..6_usize, 1..6_usize);
    let add_limit = (1..6_usize, 1..10_usize, 1..3_usize);
    let defaults = SettingsRepo::config().or_fail()?;
    let state = RwLock::new([
        lint(1, Set::new(), Some(grade_rules(&defaults)?))?,
        lint(1, Set::new(), Some(grade_rules(&defaults)?))?,
        lint(1, Set::new(), Some(grade_rules(&defaults)?))?,
    ]);
    let lexers = Memo::default();
    let run = TestRunner::new(config()).run(
        &(0..places.len(), picked, limit, add_limit),
        |(
            pick,
            picked,
            (max, words, negative, over, skip),
            (more_grade, more_words, more_negative),
        )| {
            let (fixture, at) = *places.get(pick).or_fail()?;
            let (path, original) = fixtures.get(fixture).or_fail()?;
            let mut body = StrBuf::new();
            for (word, gap) in &picked {
                body.push_str(word);
                body.push_str(gap);
            }
            body.push('.');
            let text = paste(original, (at, at + 4), body.as_str())?;
            let mut case = StrBuf::new();
            write!(case, "{path}\n{text}").or_fail()?;
            steps.send(Step::Case(case.take())).or_fail()?;
            let mut guard = state.try_write().or_fail()?;
            for (lint, add) in guard
                .iter_mut()
                .zip([(0, 0, 0), (more_grade, more_words, more_negative)])
            {
                let grade = lint.grade_rules.as_mut().or_fail()?;
                grade.include =
                    PickTree::new(&lint.config.files, &[Str::from("**")], &[]).or_fail()?;
                grade.max_grade = Num::from(max + add.0);
                grade.max_words = words + add.1;
                grade.max_negative_words = negative + add.2;
                grade.formulas_over_grade = over;
                grade.skip_sentences_shorter_than = skip;
            }
            guard.get_mut(2).or_fail()?.words =
                picked.iter().map(|(word, _gap)| Str::from(*word)).collect();
            drop(guard);
            let lints = state.try_read().or_fail()?;
            let [base, more, allowed] = &*lints;
            let file = FilePath::from(path.as_ref());
            let Some(spans) =
                text_spans(base, &lexers, &file, (original, &text), (at, body.as_str()))?
            else {
                return Ok(());
            };
            spans_ok(&text, &spans)?;
            let mut want = StrBuf::new();
            for (word, _gap) in &picked {
                want.push(' ');
                want.push_str(word);
            }
            want.push(' ');
            verify_that!(
                graded_words(base, &text, &spans).as_str(),
                contains_substring(want.as_str())
            )
            .failure_message(text.as_ref())?;
            let first = tally(&hits(base, &lexers, path, &text)?);
            verify_that!(tally(&hits(more, &lexers, path, &text)?).0, le(first.0))?;
            verify_that!(tally(&hits(allowed, &lexers, path, &text)?).1, le(first.1))?;
            drop(lints);
            Ok(())
        },
    );
    failures(run.err())
}

fn grade_rules(config: &Config) -> Result<GradeRuleSet> {
    Ok(GradeRuleSet {
        include: PickTree::new(&config.files, &[Str::from("*.md")], &[]).or_fail()?,
        max_file_bytes: usize::MAX,
        max_grade: Num::from(0),
        max_negative_words: usize::MAX,
        max_words: usize::MAX,
        skip_sentences_shorter_than: 1,
        formulas_over_grade: 0,
    })
}

fn graded_words(lint: &Lint, text: &str, spans: &[Span]) -> StrBuf {
    let mut graded = StrBuf::new();
    for sentence in lint.graded(text, spans) {
        for word in sentence
            .text
            .split(|ch: char| !ch.is_alphabetic())
            .filter(|word| !word.is_empty())
        {
            graded.push(' ');
            graded.push_str(&Str::lowercase(word));
        }
    }
    graded.push(' ');
    graded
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

fn hits<'lint>(
    lint: &'lint Lint,
    lexers: &Memo<Lexer>,
    path: &str,
    text: &str,
) -> Result<Vec<Hit<'lint>>> {
    Ok(LintService::check(lint, lexers, FilePath::from(path), text)
        .or_fail()?
        .hits)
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
        &SettingsRepo::builtin()?.files,
        Source {
            path: FilePath::from("jargonlint.toml"),
            text: Str::from(text),
        },
    )?;
    ConfigCheck::run(&config)?;
    Casing::check_names(&config.path)?;
    Ok(config)
}

fn leaves(table: &Table, prefix: &str, found: &mut Vec<Str>) -> Result<()> {
    for (key, value) in table {
        let mut path = StrBuf::new();
        write!(path, "{prefix}{key}").or_fail()?;
        if let Value::Table(below) = value {
            path.push('.');
            leaves(below, path.as_str(), found)?;
        } else {
            found.push(path.take());
        }
    }
    Ok(())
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
    grade_rules: Option<GradeRuleSet>,
) -> Result<Lint> {
    let mut config = SettingsRepo::config().or_fail()?;
    config.words.skip_shorter_than = skip_words_shorter_than;
    config.words.skip_longer_than = 30;
    config.comments.keep = Vec::with_capacity(usize::MIN);
    config.output.cut_quotes_longer_than = 60;
    config.syntax = layered("").or_fail()?.syntax;
    Ok(Lint {
        name_pick: PickTree::new(&config.files, &[], &[]).or_fail()?,
        text_pick: PickTree::new(&config.files, &[], &[]).or_fail()?,
        symbol_pick: PickTree::new(&config.files, &[Str::from("**")], &[]).or_fail()?,
        dictionary: SyllableRepo::dictionary(),
        grade_rules,
        config,
        strip: Vec::with_capacity(usize::MIN),
        symbols: Set::new(),
        terms: None,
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

fn merged_lint(mut config: Config) -> Result<Lint> {
    let grade = &config.grade;
    let grade_rules = GradeRuleSet {
        include: PickTree::new(&config.files, &[Str::from("*.md")], &[]).or_fail()?,
        max_file_bytes: grade.max_file_bytes,
        max_grade: Num(grade.max.0),
        max_negative_words: grade.max_negative_words,
        max_words: grade.max_words,
        skip_sentences_shorter_than: grade.skip_sentences_shorter_than,
        formulas_over_grade: grade.formulas_over,
    };
    let strip = config
        .comments
        .strip
        .drain(..)
        .map(|target| {
            Ok(StripTarget {
                files: PickTree::new(&config.files, &target.check, &target.skip).or_fail()?,
                keep: target.keep,
                place: target.place,
                kind: target.kind,
                form: target.form,
            })
        })
        .collect::<Result<_>>()?;
    Ok(Lint {
        name_pick: PickTree::new(&config.files, &[], &[]).or_fail()?,
        text_pick: PickTree::new(&config.files, &[], &[]).or_fail()?,
        symbol_pick: PickTree::new(&config.files, &[Str::from("**")], &[]).or_fail()?,
        dictionary: SyllableRepo::dictionary(),
        grade_rules: Some(grade_rules),
        strip,
        config,
        symbols: Set::new(),
        terms: None,
        words: Set::new(),
    })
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

fn name_check(naming: &Naming<'_>, name: &str, folder: bool) -> (bool, Option<Str>) {
    match naming
        .check(&FilePath::from(name), folder)
        .into_iter()
        .next()
    {
        None => (true, None),
        Some(Problem::Name {
            fault: _fault,
            rename,
        }) => (false, rename),
        Some(_other) => (false, None),
    }
}

fn name_error(error: &RunError) -> bool {
    matches!(
        error,
        RunError::NameAffix { case: _case }
            | RunError::NameCase { case: _case }
            | RunError::NameProbe { case: _case }
    ) || matches!(error, RunError::NamePreset { preset: _preset })
        || matches!(error, RunError::NameKind { kind: _kind })
        || matches!(
            error,
            RunError::NameStyle {
                case: _case,
                style: _style
            }
        )
}

fn name_fields() -> Vec<Field> {
    vec![
        (
            "path.limits.max_name_bytes",
            (1..500_i64).prop_map(Value::Integer).boxed(),
            Just(Value::Integer(0)).boxed(),
            |config| int(config.path.limits.max_name_bytes),
        ),
        (
            "path.limits.max_path_bytes",
            (1..5000_i64).prop_map(Value::Integer).boxed(),
            Just(Value::Integer(0)).boxed(),
            |config| int(config.path.limits.max_path_bytes),
        ),
    ]
}

fn name_words() -> BoxedStrategy<Vec<Str>> {
    let heads = select(NAME_HEADS.as_slice());
    let seconds = select(NAME_HEADS.as_slice());
    let tails = vec(select(NAME_TAILS.as_slice()), 0..6_usize);
    vec((heads, seconds, tails), 1..5_usize)
        .prop_map(|words| {
            words
                .into_iter()
                .map(|(head, second, tail)| {
                    let mut word = StrBuf::new();
                    word.push(head);
                    word.push(second);
                    for ch in tail {
                        word.push(ch);
                    }
                    word.take()
                })
                .collect()
        })
        .boxed()
}

fn named<Value>(result: AppError<Value>, language: Option<&Str>) -> Result<Option<Value>> {
    let name = match result {
        Ok(value) => return Ok(Some(value)),
        Err(RunError::Hole {
            language: name,
            open: _open,
        }) => name,
        Err(RunError::NoParser { language: name }) => name,
        Err(RunError::Parser {
            language: name,
            source: _source,
        }) => name,
        Err(RunError::Token {
            language: name,
            token: _token,
        }) => name,
        Err(other) => return verify_that!(Some(other), none()).map(|()| None),
    };
    language.map_or(Ok(()), |language| verify_that!(&name, eq(language)))?;
    Ok(None)
}

fn oracle_kinds(config: &PathConfig, pos: &HashMap<&str, &str>, word: &str) -> Vec<Str> {
    if let Some(kinds) = config.kinds_of.get(word) {
        return kinds.iter().map(|kind| Str::from(kind.as_ref())).collect();
    }
    let word = config.short_words.get(word).map_or(word, AsRef::as_ref);
    let Some(letters) = pos.get(word) else {
        return Vec::with_capacity(usize::MIN);
    };
    let mut kinds: Vec<Str> = config
        .kind_letters
        .iter()
        .filter(|(_kind, want)| letters.chars().any(|letter| want.contains(letter)))
        .map(|(kind, _want)| Str::from(kind.as_ref()))
        .collect();
    kinds.sort();
    kinds
}

fn overridden(config: &mut Config, language: &str, table: &Table) -> Result<()> {
    config.syntax.parsers.clear();
    config.syntax.parsers.extend([(
        Str::from(language),
        Str::from(toml::to_string(table).or_fail()?.as_str()),
    )]);
    Ok(())
}

fn paste(text: &str, (from, to): (usize, usize), with: &str) -> Result<Str> {
    let mut out = StrBuf::new();
    out.push_str(text.get(..from).or_fail()?);
    out.push_str(with);
    out.push_str(text.get(to..).or_fail()?);
    Ok(out.take())
}

fn picked(builtins: &[(Str, Table)]) -> BoxedStrategy<Value> {
    prop_oneof![3_u32 => select(pool(builtins)), 1_u32 => value()].boxed()
}

fn picks() -> BoxedStrategy<(Vec<CommentForm>, Vec<CommentKind>, Vec<CommentPlace>)> {
    (
        vec(
            select(vec![CommentForm::Block, CommentForm::Line]),
            1..3_usize,
        ),
        vec(
            select(vec![CommentKind::Doc, CommentKind::Normal]),
            1..3_usize,
        ),
        vec(
            select(vec![CommentPlace::OwnLine, CommentPlace::Trailing]),
            1..3_usize,
        ),
    )
        .boxed()
}

fn plain_cases(config: &PathConfig) -> Vec<(&Str, &NameCase)> {
    let mut cases: Vec<(&Str, &NameCase)> = config
        .cases
        .iter()
        .filter(|(_name, case)| case.pattern.is_none())
        .collect();
    cases.sort_by(|left, right| left.0.cmp(right.0));
    cases
}

fn pool(builtins: &[(Str, Table)]) -> Vec<Value> {
    let mut found: BTreeSet<&str> = PATTERNS.into_iter().collect();
    for (name, table) in builtins {
        let _added = found.insert(name.as_ref());
        for region in table
            .get("regions")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            if let Some(region) = region.as_table() {
                found.extend(region.values().filter_map(Value::as_str));
            }
        }
    }
    found.into_iter().map(Value::from).collect()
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

fn regions(table: &mut Table) -> Option<&mut Vec<Value>> {
    match table.get_mut("regions") {
        Some(Value::Array(list)) => Some(list),
        _ => None,
    }
}

fn respell(config: &PathConfig, case: &NameCase, name: &str) -> Option<Str> {
    let pieces = Casing::split(config, case, name)?;
    let lower: Vec<Str> = pieces.iter().map(|piece| Str::lowercase(piece)).collect();
    let words: Vec<&str> = lower.iter().map(AsRef::as_ref).collect();
    Casing::render(config, case, &words)
}

fn sample_fail(sample: &mut Sample, name: &str, error: impl Display) -> Result<()> {
    let mut message = StrBuf::new();
    write!(message, "{name}: {error}").or_fail()?;
    sample.failed.push(message.take());
    Ok(())
}

fn sample_file(
    steps: &Sender<Step>,
    setup: (&RwLock<Lint>, &Memo<Lexer>),
    path: &Path,
    sample: &mut Sample,
) -> Result<()> {
    let (Ok(bytes), Some(name)) = (fs::read(path), path.to_str()) else {
        return Ok(());
    };
    if u64::try_from(bytes.len()).or_fail()? > sample.limit {
        return Ok(());
    }
    let Ok(text) = Str::from_utf8(bytes) else {
        return Ok(());
    };
    let file = FilePath::from(name);
    let read = setup.0.try_read().or_fail()?;
    let lint = &*read;
    let kind = match Parsing::language(&file, &text, &lint.config.syntax) {
        Ok(Some(parser)) => Str::from(parser),
        Ok(None) => return Ok(()),
        Err(error) => return sample_fail(sample, name, RunFault(error)),
    };
    steps.send(Step::Case(Str::from(name))).or_fail()?;
    let start = Instant::now();
    let checked = LintService::check(lint, setup.1, FilePath::from(name), &text);
    let wait = usize::try_from(start.elapsed().as_micros()).or_fail()?;
    let mut tally = (text.len(), usize::MIN, usize::MIN, wait);
    let lines: Vec<usize> = text.split('\n').map(|row| row.chars().count()).collect();
    match checked {
        Ok(found) => {
            for hit in &found.hits {
                tally.1 += usize::from(matches!(
                    &hit.problem,
                    Problem::UnknownWord {
                        word: _word,
                        kind: _kind
                    }
                ));
                let row = hit.line.checked_sub(1).and_then(|at| lines.get(at));
                let inside = row.is_some_and(|width| hit.col <= width + 1);
                let named = matches!(
                    &hit.problem,
                    Problem::Name {
                        fault: _fault,
                        rename: _rename
                    }
                );
                if !inside && !named {
                    let mut message = StrBuf::new();
                    write!(
                        message,
                        "hit at {}:{} is after the line end",
                        hit.line, hit.col
                    )
                    .or_fail()?;
                    sample_fail(sample, name, message.as_str())?;
                }
            }
        }
        Err(error) => sample_fail(sample, name, RunFault(error))?,
    }
    match ParseService::spans(setup.1, &file, &text, &lint.config.syntax) {
        Ok(spans) => {
            if let Err(error) = spans_ok(&text, &spans) {
                sample_fail(sample, name, error)?;
            }
            for sentence in lint.graded(&text, &spans) {
                let words = sentence.text.split_whitespace().count();
                tally.2 += words;
                let mut place = StrBuf::new();
                let snippet = Str::snippet(&sentence.text, 300, lint.config.words.ellipsis);
                write!(place, "{name}:{}: {snippet}", sentence.line).or_fail()?;
                let escape = ESCAPES.iter().any(|leak| sentence.text.contains(leak));
                match (words > LONG_SENTENCE, escape) {
                    (true, _) => sample.long.push((words, place.take())),
                    (false, true) => sample.escapes.push(place.take()),
                    (false, false) => {}
                }
            }
        }
        Err(error) => sample_fail(sample, name, RunFault(error))?,
    }
    drop(read);
    let all = (
        vec![CommentForm::Block, CommentForm::Line],
        vec![CommentKind::Doc, CommentKind::Normal],
        vec![CommentPlace::OwnLine, CommentPlace::Trailing],
    );
    if let Err(error) = strip_ok(steps, setup, (name, &text), all) {
        sample_fail(sample, name, error)?;
    }
    if let Some(time) = (text.len() >= RUN_MIN_BYTES)
        .then(|| (wait * 1024).checked_div(text.len()))
        .flatten()
    {
        sample.long_runs.push((time, Str::from(name)));
    }
    let kind_tally = sample.kinds.entry(kind).or_default();
    kind_tally.0 += tally.0;
    kind_tally.1 += tally.1;
    kind_tally.2 += tally.2;
    kind_tally.3 += tally.3;
    Ok(())
}

fn sample_files(dir: &Path, files: &mut Vec<PathBuf>) -> Result<()> {
    for entry in fs::read_dir(dir).or_fail()? {
        let entry = entry.or_fail()?;
        let kind = entry.file_type().or_fail()?;
        match (kind.is_dir(), entry.file_name() == ".git") {
            (false, _) => files.push(entry.path()),
            (true, false) => sample_files(&entry.path(), files)?,
            (true, true) => {}
        }
    }
    Ok(())
}

fn sample_middle(mut values: Vec<usize>) -> usize {
    values.sort_unstable();
    values.get(values.len() >> 1).copied().into_iter().sum()
}

fn sample_report(sample: &mut Sample, none: &[Str]) -> Result<Str> {
    let mut out = StrBuf::new();
    writeln!(
        out,
        "# Sample repos\n\n## Failures: {}\n",
        sample.failed.len()
    )
    .or_fail()?;
    for failed in &sample.failed {
        writeln!(out, "- {failed}").or_fail()?;
    }
    sample.long.sort_by_key(|(words, _place)| Reverse(*words));
    writeln!(out, "\n## Long sentences: {}\n", sample.long.len()).or_fail()?;
    for (words, place) in sample.long.iter().take(REPORT_TOP) {
        writeln!(out, "- {words} words, {place}").or_fail()?;
    }
    sample.escapes.sort();
    writeln!(out, "\n## Escapes in text: {}\n", sample.escapes.len()).or_fail()?;
    for place in sample.escapes.iter().take(REPORT_TOP) {
        writeln!(out, "- {place}").or_fail()?;
    }
    let per_kb = |count: usize, bytes: usize| (count * 1024).checked_div(bytes).into_iter().sum();
    let mut kinds: Vec<_> = sample.kinds.iter().collect();
    kinds.sort();
    let times: Vec<[usize; 3]> = kinds
        .iter()
        .map(|(_kind, tally)| {
            [
                per_kb(tally.1, tally.0),
                per_kb(tally.2, tally.0),
                per_kb(tally.3, tally.0),
            ]
        })
        .collect();
    let normal: Vec<usize> = (0..3)
        .map(|at| {
            sample_middle(
                times
                    .iter()
                    .filter_map(|time| time.get(at).copied())
                    .collect(),
            )
        })
        .collect();
    writeln!(out, "\n## File types\n\n| Parser | KB | Checked words/KB | Graded words/KB | Time us/KB | Odd |\n| --- | --- | --- | --- | --- | --- |").or_fail()?;
    for ((kind, tally), per) in kinds.iter().zip(&times) {
        let [checked, graded, time] = *per;
        let over = per
            .iter()
            .zip(&normal)
            .any(|(value, middle)| *value > middle * OVER_TIMES);
        let odd = if over || (tally.1 == 0 && tally.2 == 0) {
            "yes"
        } else {
            ""
        };
        writeln!(
            out,
            "| {kind} | {} | {checked} | {graded} | {time} | {odd} |",
            tally.0.div_ceil(1024)
        )
        .or_fail()?;
    }
    let middle = sample_middle(sample.long_runs.iter().map(|(time, _name)| *time).collect());
    sample
        .long_runs
        .retain(|(time, _name)| *time > middle * OVER_TIMES);
    sample.long_runs.sort_by_key(|(time, _name)| Reverse(*time));
    writeln!(out, "\n## Long runs: {}\n", sample.long_runs.len()).or_fail()?;
    for (time, name) in sample.long_runs.iter().take(REPORT_TOP) {
        writeln!(out, "- {time} us/KB, {name}").or_fail()?;
    }
    writeln!(out, "\n## Parsers with no files: {}\n", none.len()).or_fail()?;
    for parser in none {
        writeln!(out, "- {parser}").or_fail()?;
    }
    Ok(out.take())
}

fn sample_threads(repo: &Path, out: &Path, sample: &mut Sample) -> Result<()> {
    let name = repo.to_str().or_fail()?;
    let mut reports = Vec::with_capacity(2);
    for (config, report, threads) in [
        ("one.toml", "one.txt", "threads = 1\n"),
        ("many.toml", "many.txt", "threads = 64\n"),
    ] {
        let (config, report) = (out.join(config), out.join(report));
        fs::write(&config, threads).or_fail()?;
        let _gone = fs::remove_file(&report);
        let response = LintController::lint(LintRequest {
            command: None,
            format: Some(Format::Unix),
            input: Input {
                config: Some(config),
                ignore_patterns: Vec::with_capacity(usize::MIN),
                paths: vec![repo.to_path_buf()],
                stdin: false,
                stdin_filename: None,
            },
            list_files: false,
            output_file: Some(out.join(&report)),
            overrides: OverrideSet::default(),
        });
        let (Ok(written), false) = (fs::read(report), matches!(response, LintResponse::Broken))
        else {
            sample_fail(sample, name, "the lint run failed")?;
            continue;
        };
        reports.push(written);
    }
    if reports.first() != reports.last() {
        sample_fail(sample, name, "threads = 1 and threads = 64 differ")?;
    }
    Ok(())
}

fn snap(text: &str, at: usize) -> usize {
    text.floor_char_boundary(at.wrapping_rem(text.len().saturating_add(1)))
}

fn spans_ok(text: &str, spans: &[Span]) -> Result<()> {
    for span in spans {
        verify_that!(span.start < span.end || text.is_empty(), eq(true))?;
        verify_that!(text.get(span.start..span.end), some(anything()))?;
    }
    for pair in spans.windows(2) {
        if let [before, after] = pair {
            verify_that!(before.end, le(after.start))?;
        }
    }
    Ok(())
}

fn split_at(before: char, ch: char, next: Option<char>) -> bool {
    (before.is_lowercase() && ch.is_uppercase())
        || (before.is_uppercase() && ch.is_uppercase() && next.is_some_and(char::is_lowercase))
}

fn spoil() -> BoxedStrategy<Spoil> {
    prop_oneof![
        Just(("wrods", Value::Array(Vec::with_capacity(usize::MIN)))),
        Just(("names.portable", Value::Array(vec![Value::from("nope")]))),
        Just(("path.limits.chars", Value::from("("))),
        Just(("names.word_kinds", Value::from("noun"))),
        Just(("path.kinds_of.error", Value::from("noun"))),
        Just(("path.kind_letters.noun", Value::Integer(1))),
        Just(("path.word", Value::from("("))),
        Just(("grade.formulas_over", Value::from("3"))),
        Just(("output.cut_quotes_longer_than", Value::Table(Table::new()))),
        (
            select(["grade.max", "grade.rounding_scale", "formulas.smog_sample"].as_slice()),
            select([f64::NAN, f64::INFINITY, f64::NEG_INFINITY].as_slice()),
        )
            .prop_map(|(path, value)| (path, Value::Float(value))),
    ]
    .boxed()
}

fn strip_all() -> Value {
    let mut target = Table::new();
    put(&mut target, "check", Value::Array(vec![Value::from("**")]));
    Value::Array(vec![Value::Table(target)])
}

fn strip_ok(
    steps: &Sender<Step>,
    (state, lexers): (&RwLock<Lint>, &Memo<Lexer>),
    (path, text): (&str, &str),
    (form, kind, place): (Vec<CommentForm>, Vec<CommentKind>, Vec<CommentPlace>),
) -> TestCaseResult {
    let mut case = StrBuf::new();
    write!(case, "{path}\n{text}").or_fail()?;
    steps.send(Step::Case(case.take())).or_fail()?;
    let mut write = state.try_write().or_fail()?;
    let picked = write.strip.first_mut().or_fail()?;
    picked.form = form;
    picked.kind = kind;
    picked.place = place;
    drop(write);
    let read = state.try_read().or_fail()?;
    let lint = &*read;
    let file = FilePath::from(path);
    let strip = |input: &str| -> Result<(Vec<Cut>, Str)> {
        let (all, words) = (&lint.config.comments, &lint.config.words);
        let found = ParseService::comments(lexers, &file, input, &lint.config.syntax, all);
        let target = lint.strip.first().or_fail()?;
        let cuts = Strip::select(input, found.or_fail()?, target, &all.keep, words.newline);
        let mut out = Strip::apply(input, &cuts, words, &all.space);
        Ok((cuts, out.take()))
    };
    let (cuts, out) = strip(text)?;
    let done = StripService::until_done(lint, lexers, &file, text, &cuts).or_fail()?;
    if let Some((_count, done)) = &done {
        let (again, second) = strip(done)?;
        verify_that!(again, is_empty())?;
        verify_that!(second.as_ref(), eq(done.as_ref()))?;
    }
    let space_text = Strip::space(text, &cuts, &lint.config.comments.space);
    let language = Parsing::language(&file, text, &lint.config.syntax)
        .or_fail()?
        .or_fail()?;
    let (mut before, mut space_tokens, mut after) = (
        Vec::with_capacity(usize::MIN),
        Vec::with_capacity(usize::MIN),
        Vec::with_capacity(usize::MIN),
    );
    let depth = lint.config.syntax.depth;
    code_tokens(lexers, language, text, &lint.config, depth, &mut before)?;
    code_tokens(
        lexers,
        language,
        space_text.as_str(),
        &lint.config,
        depth,
        &mut space_tokens,
    )?;
    code_tokens(lexers, language, &out, &lint.config, depth, &mut after)?;
    let between = cuts.iter().any(|cut| {
        let code = |part: Option<&str>| part.is_some_and(|part| !part.trim().is_empty());
        let head = text
            .get(..cut.comment.start)
            .and_then(|head| head.rsplit('\n').next());
        let tail = text
            .get(cut.comment.end..)
            .and_then(|tail| tail.split('\n').next());
        code(head) && code(tail)
    });
    if done.is_some() && !between {
        verify_that!(after, any![eq(&before), eq(&space_tokens)])?;
    }
    let mut kept = StrBuf::new();
    let mut cursor = 0;
    for cut in &cuts {
        let mark = text
            .get(cut.comment.start..)
            .and_then(|body| body.chars().next())
            .filter(|_mark| cut.comment.token.join && cut.place == CommentPlace::Trailing)
            .map_or(0, char::len_utf8);
        kept.push_str(text.get(cursor..cut.comment.start + mark).or_fail()?);
        cursor = cursor.max(cut.comment.end);
    }
    kept.push_str(text.get(cursor..).or_fail()?);
    let solid = |part: &str| -> Str {
        let mut found = StrBuf::new();
        for piece in part.split_whitespace() {
            found.push_str(piece);
        }
        found.take()
    };
    verify_that!(solid(&out), eq(&solid(kept.as_str())))?;
    let hits = LintService::check(lint, lexers, FilePath::from(path), text).or_fail()?;
    let comments = hits
        .hits
        .iter()
        .filter(|hit| {
            matches!(
                hit.problem,
                Problem::Comment {
                    place: _place,
                    kind: _kind,
                    form: _form
                }
            )
        })
        .count();
    drop(read);
    verify_that!(comments, eq(cuts.len()))?;
    Ok(())
}

fn strip_setup() -> Result<(RwLock<Lint>, Memo<Lexer>)> {
    let mut lint = lint(1, Set::new(), None)?;
    lint.config.comments.keep = layered("").or_fail()?.comments.keep;
    let files = PickTree::new(&lint.config.files, &[Str::from("**")], &[]).or_fail()?;
    lint.strip.push(StripTarget {
        files,
        keep: Vec::with_capacity(usize::MIN),
        place: Vec::with_capacity(usize::MIN),
        kind: Vec::with_capacity(usize::MIN),
        form: Vec::with_capacity(usize::MIN),
    });
    Ok((RwLock::new(lint), Memo::default()))
}

fn take(current: &mut StrBuf, start: usize, found: &mut Vec<(usize, Str)>) {
    if !current.is_empty() {
        found.push((start, Str::lowercase(current.as_str())));
        current.clear();
    }
}

fn tally(found: &[Hit<'_>]) -> (usize, usize) {
    let sentences = found
        .iter()
        .filter(|hit| {
            matches!(
                &hit.problem,
                Problem::Grade {
                    mean: _mean,
                    over: _over,
                    formulas: _formulas,
                    limit: _limit,
                    sentence: _sentence,
                }
            ) || matches!(
                &hit.problem,
                Problem::Long {
                    words: _words,
                    limit: _limit,
                    sentence: _sentence,
                }
            ) || matches!(
                &hit.problem,
                Problem::NegativeWords {
                    count: _count,
                    limit: _limit,
                    sentence: _sentence,
                }
            )
        })
        .count();
    let unknown = found
        .iter()
        .filter(|hit| {
            matches!(
                &hit.problem,
                Problem::UnknownWord {
                    word: _word,
                    kind: _kind,
                }
            )
        })
        .count();
    (sentences, unknown)
}

fn text_lines() -> BoxedStrategy<Vec<Str>> {
    let word = "[a-z]{1,8}[.?!]?";
    vec(
        vec(word, 0..8_usize).prop_map(|words| joined(&words, " ")),
        0..10_usize,
    )
    .boxed()
}

fn text_places(fixtures: &[(Str, Str)]) -> Result<Vec<(usize, usize)>> {
    let defaults = SettingsRepo::config().or_fail()?;
    let syntax = layered("").or_fail()?.syntax;
    let lexers = Memo::default();
    let mut found = Vec::with_capacity(usize::MIN);
    let edge =
        |ch: Option<char>, ends: &str| ch.is_none_or(|ch| ch.is_whitespace() || ends.contains(ch));
    for (file, (path, text)) in fixtures.iter().enumerate() {
        let spans = ParseService::spans(
            &lexers,
            &FilePath::from(path.as_ref()),
            text,
            &defaults.syntax,
        )
        .or_fail()?;
        for (at, _place) in text.match_indices("zork") {
            let before = text.get(..at).and_then(|head| head.chars().next_back());
            let after = text.get(at + 4..).and_then(|tail| tail.chars().next());
            if edge(before, "\"'>`")
                && edge(after, "\"'<`.,")
                && spans.iter().any(|span| {
                    span.start <= at && at + 4 <= span.end && syntax.grade.contains(&span.kind)
                })
            {
                found.push((file, at));
            }
        }
    }
    Ok(found)
}

fn text_spans(
    lint: &Lint,
    lexers: &Memo<Lexer>,
    file: &FilePath,
    (original, text): (&str, &str),
    (at, body): (usize, &str),
) -> Result<Option<Vec<Span>>> {
    let code = |input: &str, from: usize, to: usize| -> Result<Vec<Str>> {
        ParseService::spans(lexers, file, input, &lint.config.syntax)
            .or_fail()?
            .into_iter()
            .filter(|span| {
                !lint.config.syntax.grade.contains(&span.kind)
                    && (span.end <= from || span.start >= to)
            })
            .map(|span| Ok(Str::from(input.get(span.start..span.end).or_fail()?)))
            .collect()
    };
    if code(text, at, at + body.len())? != code(original, at, at + 4)? {
        return Ok(None);
    }
    let spans = ParseService::spans(lexers, file, text, &lint.config.syntax).or_fail()?;
    let inside = |byte: usize| {
        spans.iter().any(|span| {
            span.start <= byte && byte < span.end && lint.config.syntax.grade.contains(&span.kind)
        })
    };
    Ok(body
        .char_indices()
        .filter(|(_offset, ch)| ch.is_alphabetic())
        .all(|(offset, _ch)| inside(at + offset))
        .then_some(spans))
}

fn tricky_char() -> BoxedStrategy<char> {
    prop_oneof![
        8_u32 => select(CHARS.as_slice()),
        1_u32 => any::<char>().prop_filter("one line", |ch| !matches!(ch, '\n' | '\r')),
        1_u32 => Just('\u{1c5}'),
    ]
    .boxed()
}

fn unchecked(text: &str) -> AppError<Config> {
    let mut config = layered(text)?;
    config.words.skip_shorter_than = usize::MAX;
    Ok(config)
}

fn user_config() -> BoxedStrategy<(Vec<Pick>, Option<Spoil>)> {
    let picks: Vec<BoxedStrategy<Option<Pick>>> = fields()
        .into_iter()
        .chain(name_fields())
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

fn value() -> BoxedStrategy<Value> {
    let leaf = prop_oneof![
        any::<bool>().prop_map(Value::Boolean),
        any::<i64>().prop_map(Value::Integer),
        select([0_i64, 1, -1, 1024, 1025, i64::MAX].as_slice()).prop_map(Value::Integer),
        any::<f64>().prop_map(Value::Float),
        select(PATTERNS.as_slice()).prop_map(Value::from),
        "\\PC{0,6}".prop_map(Value::from),
    ];
    leaf.prop_recursive(2, 8, 3, |inner| {
        (any::<bool>(), vec(("[a-z]{1,5}", inner), 0..3_usize)).prop_map(|(array, pairs)| {
            if array {
                Value::Array(pairs.into_iter().map(|(_key, value)| value).collect())
            } else {
                Value::Table(pairs.into_iter().collect())
            }
        })
    })
    .boxed()
}

fn watched(run: fn(&Sender<Step>) -> Result<Vec<Str>>) -> Result<()> {
    let (steps, watch) = mpsc::channel();
    let _worker = thread::spawn(move || {
        let _sent = steps.send(Step::Done(run(&steps)));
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
        checked(&lint, &Memo::default(), "parseHTTPServer XMLHttpRequest")?,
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
        checked(&lint, &Memo::default(), "a\u{1c5}")?,
        eq(&vec![(1, Str::from("a\u{1c6}"))])
    )
}

#[gtest]
fn words_match_the_hand_split() -> Result<()> {
    let defaults = SettingsRepo::config().or_fail()?;
    let lint = lint(1, Set::new(), None)?;
    TestRunner::new(config())
        .run(&line(), |text| {
            if text.chars().any(|ch| {
                ch.is_alphabetic() != defaults.words.word.is_match(ch.encode_utf8(&mut [0_u8; 4]))
            }) {
                return Err(TestCaseError::reject(
                    "std and regex differ on Unicode version",
                ));
            }
            let mut hand = expected(&text, &defaults);
            hand.sort();
            let mut found = checked(&lint, &Memo::default(), &text)?;
            found.sort();
            verify_that!(found, eq(&hand))?;
            Ok(())
        })
        .or_fail()
}

#[gtest]
fn words_never_hold_a_split_point() -> Result<()> {
    let defaults = SettingsRepo::config().or_fail()?;
    TestRunner::new(config())
        .run(&line(), |text| {
            for (_, piece) in Tokenization::words(&defaults.words, &text) {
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
fn known_words_skip_the_suffix_rules() -> Result<()> {
    let defaults = SettingsRepo::config().or_fail()?;
    let tree = WordTreeLookup(WordTreeRepo::tree());
    TestRunner::new(config())
        .run(&"[a-z]{1,8}(s|es|ed|d|ing)?", |word| {
            let known = tree.known(&word, &defaults.prune.suffixes);
            if tree.class(&word).is_some() || known != word {
                verify_that!(tree.class(known), some(anything()))?;
            }
            if known != word {
                verify_that!(
                    defaults
                        .prune
                        .suffixes
                        .iter()
                        .any(|suffix| { word.strip_suffix(suffix.as_ref()) == Some(known) }),
                    eq(true)
                )?;
                verify_that!(tree.class(&word), none())?;
            }
            Ok(())
        })
        .or_fail()
}

#[gtest]
fn words_are_ordered_slices_at_their_columns() -> Result<()> {
    let defaults = SettingsRepo::config().or_fail()?;
    let first = defaults.words.first_col;
    TestRunner::new(config())
        .run(&line(), |text| {
            let mut end = first;
            for (col, piece) in Tokenization::words(&defaults.words, &text) {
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
    let defaults = SettingsRepo::config().or_fail()?;
    let lint = lint(1, Set::new(), Some(grade_rules(&defaults)?))?;
    let lexers = Memo::default();
    TestRunner::new(config())
        .run(&multi_line(), |text| {
            grades_ok(hits(&lint, &lexers, "a.md", &text)?)?;
            Ok(())
        })
        .or_fail()
}

#[gtest]
fn check_finds_lines_in_range() -> Result<()> {
    let defaults = SettingsRepo::config().or_fail()?;
    let first = defaults.words.first_line;
    let lint = lint(1, Set::new(), Some(grade_rules(&defaults)?))?;
    let lexers = Memo::default();
    TestRunner::new(config())
        .run(&multi_line(), |text| {
            let count = text.lines().count();
            for found in hits(&lint, &lexers, "a.md", &text)? {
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
            lint.config.words.skip_longer_than = min + 3;
            Ok(lint)
        })
        .collect::<Result<Vec<Lint>>>()?;
    let lexers = Memo::default();
    TestRunner::new(config())
        .run(&(multi_line(), 0..lints.len()), |(text, at)| {
            let lint = lints.get(at).or_fail()?;
            for found in hits(lint, &lexers, "a.txt", &text)? {
                if let Problem::UnknownWord {
                    word,
                    kind: _unused,
                } = found.problem
                {
                    verify_that!(Str::lowercase(&word), eq(&word))?;
                    verify_that!(
                        word.chars().count(),
                        ge(lint.config.words.skip_shorter_than)
                    )?;
                    verify_that!(word.chars().count(), le(lint.config.words.skip_longer_than))?;
                }
            }
            Ok(())
        })
        .or_fail()
}

#[gtest]
fn check_reports_each_word_as_its_lowercase() -> Result<()> {
    let defaults = SettingsRepo::config().or_fail()?;
    let lint = lint(1, Set::new(), None)?;
    TestRunner::new(config())
        .run(&multi_line(), |text| {
            let mut want: Vec<Str> = text
                .lines()
                .flat_map(|row| Tokenization::words(&defaults.words, row))
                .map(|(_, piece)| Str::lowercase(piece))
                .collect();
            want.sort();
            let mut found: Vec<Str> = checked(&lint, &Memo::default(), &text)?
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
    let defaults = SettingsRepo::config().or_fail()?;
    let lint = lint(1, Set::new(), None)?;
    let lexers = Memo::default();
    TestRunner::new(config())
        .run(&multi_line(), |text| {
            let mut want: Vec<(usize, usize, StrBuf)> = Vec::with_capacity(usize::MIN);
            for (row, number) in text.lines().zip(defaults.words.first_line..) {
                let mut last = false;
                for (ch, col) in row.chars().zip(defaults.words.first_col..) {
                    if ch.is_ascii() {
                        last = false;
                    } else if let (true, Some((_, _, run))) = (last, want.last_mut()) {
                        run.push(ch);
                    } else {
                        let mut run = StrBuf::new();
                        run.push(ch);
                        want.push((number, col, run));
                        last = true;
                    }
                }
            }
            let want: Vec<(usize, usize, Str)> = want
                .into_iter()
                .map(|(number, col, mut run)| (number, col, run.take()))
                .collect();
            let found: Vec<(usize, usize, Str)> = hits(&lint, &lexers, "a.txt", &text)?
                .into_iter()
                .filter_map(|found| {
                    if let Problem::Symbol(run) = found.problem {
                        Some((found.line, found.col, run))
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
    let defaults = SettingsRepo::config().or_fail()?;
    let first = defaults.words.first_line;
    TestRunner::new(config())
        .run(&multi_line(), |text| {
            let count = text.split(defaults.words.newline).count();
            let mut last = first;
            for sentence in Tokenization::sentences(&text, &defaults.words) {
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
    let defaults = SettingsRepo::config().or_fail()?;
    TestRunner::new(config())
        .run(&text_lines(), |lines| {
            let text = joined(&lines, "\n");
            let sentences = Tokenization::sentences(&text, &defaults.words);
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
    let defaults = SettingsRepo::config().or_fail()?;
    TestRunner::new(config())
        .run(&markdown(), |lines| {
            let lf = Tokenization::sentences(&joined(&lines, "\n"), &defaults.words);
            let crlf = Tokenization::sentences(&joined(&lines, "\r\n"), &defaults.words);
            verify_that!(crlf, eq(&lf))?;
            Ok(())
        })
        .or_fail()
}

#[gtest]
fn strip_keeps_the_line_count_and_maps_each_byte() -> Result<()> {
    let defaults = SettingsRepo::config().or_fail()?;
    let words = &defaults.words;
    TestRunner::new(config())
        .run(&multi_line(), |text| {
            let lines = text.matches(words.newline).count();
            let from: Vec<usize> = (0..text.len()).collect();
            for pattern in words.hide.iter().chain(&words.markup) {
                let (kept, map) = Pattern::strip_all(slice::from_ref(pattern), &text, &from, words);
                verify_that!(kept.matches(words.newline).count(), eq(lines))?;
                verify_that!(map.len(), eq(kept.len()))?;
                verify_that!(map.iter().all(|&at| at < text.len().max(1)), eq(true))?;
            }
            Ok(())
        })
        .or_fail()
}

#[gtest]
fn grades_are_five_finite_numbers() -> Result<()> {
    let defaults = SettingsRepo::config().or_fail()?;
    TestRunner::new(config())
        .run(&line(), |text| {
            let grades = ReadingLevel::grades(&text, SyllableRepo::dictionary(), &defaults);
            verify_that!(grades.len(), eq(5))?;
            verify_that!(grades.iter().all(|grade| grade.0.is_finite()), eq(true))?;
            Ok(())
        })
        .or_fail()
}

#[gtest]
fn syllables_stay_between_least_and_letters() -> Result<()> {
    let defaults = SettingsRepo::config().or_fail()?;
    let least = defaults.syllables.min_per_word;
    TestRunner::new(config())
        .run(&prop_oneof!["[a-z]{1,20}", "zq[a-z]{0,18}"], |word| {
            let count =
                ReadingLevel::syllables(&word, SyllableRepo::dictionary(), &defaults.syllables);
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
fn path_order_matches_path_cmp() -> Result<()> {
    TestRunner::new(config())
        .run(&(any_path(), any_path()), |(left, right)| {
            verify_that!(left.order(&right), eq(left.0.cmp(&right.0)))?;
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
                Err(error) if name_error(&error) => "names",
                Err(_) => "other",
            };
            verify_that!(kind, not(eq("other")))?;
            Ok(())
        })
        .or_fail()
}

#[gtest]
fn config_values_are_kept_or_named() -> Result<()> {
    let fields: Vec<Field> = fields().into_iter().chain(name_fields()).collect();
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
            let lint = merged_lint(layered(&text).or_fail()?)?;
            grades_ok(hits(
                &lint,
                &Memo::default(),
                "a.md",
                &joined(&lines, "\n"),
            )?)?;
            Ok(())
        })
        .or_fail()
}

#[gtest]
fn sample_repos_hold() -> Result<()> {
    watched(fuzz_sample)
}

#[gtest]
fn parser_spans_hold_for_mutated_fixtures() -> Result<()> {
    watched(fuzz_fixtures)
}

#[gtest]
fn mutated_parsers_lint_or_name_their_language() -> Result<()> {
    watched(fuzz_parsers)
}

#[gtest]
fn empty_region_starts_change_no_spans() -> Result<()> {
    watched(fuzz_empty_starts)
}

#[gtest]
fn graded_text_keeps_its_words_and_limit_changes_only_remove_hits() -> Result<()> {
    watched(fuzz_text)
}

#[gtest]
fn strip_keeps_code_for_mutated_fixtures() -> Result<()> {
    watched(fuzz_strip_fixtures)
}

#[gtest]
fn strip_leaves_a_file_when_a_cut_changes_code_to_a_comment() -> Result<()> {
    let (state, lexers) = strip_setup()?;
    let mut write = state.try_write().or_fail()?;
    let picked = write.strip.first_mut().or_fail()?;
    picked.form = vec![CommentForm::Block];
    picked.kind = vec![CommentKind::Normal];
    picked.place = vec![CommentPlace::OwnLine];
    drop(write);
    let read = state.try_read().or_fail()?;
    let file = FilePath::from("a.nb");
    let text = "(* zork *)#!/usr/bin/env python\nzorkName\n";
    let cuts = LintService::cuts(&read, &lexers, &file, text).or_fail()?;
    verify_that!(cuts.len(), eq(1))?;
    let done = StripService::until_done(&read, &lexers, &file, text, &cuts).or_fail()?;
    drop(read);
    verify_that!(done, none())
}

#[gtest]
fn strip_keeps_code_for_any_text() -> Result<()> {
    watched(fuzz_strip_text)
}

#[gtest]
fn any_key_and_value_fails_only_as_config() -> Result<()> {
    watched(fuzz_config)
}

#[gtest]
fn every_case_splits_back_what_the_case_renders() -> Result<()> {
    let defaults_path = SettingsRepo::config().or_fail()?.path;
    let cases = plain_cases(&defaults_path);
    verify_that!(cases, not(is_empty()))?;
    TestRunner::new(config())
        .run(&name_words(), |words| {
            for (name, case) in &cases {
                let most = case
                    .max_words
                    .map_or(words.len(), |most| most.min(words.len()));
                let some: Vec<&str> = words.iter().take(most).map(AsRef::as_ref).collect();
                let want: Vec<Str> = some.iter().map(|word| Str::from(*word)).collect();
                let rendered = Casing::render(&defaults_path, case, &some).or_fail()?;
                let pieces = Casing::split(&defaults_path, case, &rendered).or_fail()?;
                let lower: Vec<Str> = pieces.iter().map(|piece| Str::lowercase(piece)).collect();
                verify_that!((name, lower), eq(&(name, want)))?;
            }
            Ok(())
        })
        .or_fail()
}

#[gtest]
fn every_split_name_renders_to_a_fixed_point() -> Result<()> {
    let defaults_path = SettingsRepo::config().or_fail()?.path;
    let cases = plain_cases(&defaults_path);
    let name = vec(select(NAME_CHARS.as_slice()), 0..16_usize).prop_map(|chars| {
        let mut name = StrBuf::new();
        for ch in chars {
            name.push(ch);
        }
        name.take()
    });
    TestRunner::new(config())
        .run(&name, |name| {
            for (case_name, case) in &cases {
                let Some(once) = respell(&defaults_path, case, &name) else {
                    continue;
                };
                let twice = respell(&defaults_path, case, &once).or_fail()?;
                verify_that!((case_name, &name, twice), eq(&(case_name, &name, once)))?;
            }
            Ok(())
        })
        .or_fail()
}

#[gtest]
fn affixes_strip_back_to_the_words_in_every_case() -> Result<()> {
    let defaults_path = SettingsRepo::config().or_fail()?.path;
    let cases = plain_cases(&defaults_path);
    let input = (name_words(), name_words(), name_words());
    TestRunner::new(config())
        .run(&input, |(fronts, words, backs)| {
            let prefix = fronts.first().or_fail()?;
            let suffix = backs.first().or_fail()?;
            for (name, case) in &cases {
                if case.max_words.is_some_and(|most| most < 3_usize) {
                    continue;
                }
                let mut all: Vec<&str> = vec![prefix.as_ref()];
                all.extend(words.iter().map(AsRef::as_ref));
                all.push(suffix.as_ref());
                let stem = Casing::render(&defaults_path, case, &all).or_fail()?;
                let rule = NameRule {
                    case: Str::from(name.as_ref()),
                    each: Vec::with_capacity(usize::MIN),
                    first: Vec::with_capacity(usize::MIN),
                    last: Vec::with_capacity(usize::MIN),
                    prefix: vec![Str::from(prefix.as_ref())],
                    suffix: vec![Str::from(suffix.as_ref())],
                };
                let core: Vec<Str> = Casing::matched(&defaults_path, &rule, &stem)
                    .or_fail()?
                    .iter()
                    .map(|piece| Str::lowercase(piece))
                    .collect();
                verify_that!((name, &core), eq((name, &words)))?;
            }
            Ok(())
        })
        .or_fail()
}

#[gtest]
fn every_rename_passes_the_check() -> Result<()> {
    let defaults_path = SettingsRepo::config().or_fail()?.path;
    let cases = plain_cases(&defaults_path);
    let configs: Vec<Config> = cases
        .iter()
        .map(|(name, _case)| {
            let mut text = StrBuf::new();
            write!(
                text,
                "[path]\ncheck = [\"**\"]\nportable = []\nfiles = \"{name}\"\n"
            )
            .or_fail()?;
            unchecked(&text.take()).or_fail()
        })
        .collect::<Result<_>>()?;
    let namings: Vec<Naming<'_>> = configs
        .iter()
        .map(|config| Naming::new(config, PosRepo::parts_of_speech(), FileRepo::here()).or_fail())
        .collect::<Result<_>>()?;
    TestRunner::new(config())
        .run(&name_words(), |words| {
            let all: Vec<&str> = words.iter().map(AsRef::as_ref).collect();
            for (given_name, given) in &cases {
                let stem = Casing::render(&defaults_path, given, &all).or_fail()?;
                let mut file = StrBuf::new();
                write!(file, "{stem}.md").or_fail()?;
                let file = file.take();
                for ((want_name, want), naming) in cases.iter().zip(&namings) {
                    let fits = want.max_words.is_none_or(|most| most >= all.len());
                    let (passed, rename) = name_check(naming, &file, false);
                    if given_name == want_name && fits {
                        verify_that!((want_name, &file, passed), eq((want_name, &file, true)))?;
                    }
                    if !passed && fits {
                        verify_that!(
                            (want_name, &file, &rename),
                            (anything(), anything(), some(anything()))
                        )?;
                    }
                    if let Some(rename) = rename {
                        let again = name_check(naming, &rename, false).0;
                        verify_that!((want_name, &rename, again), eq((want_name, &rename, true)))?;
                    }
                }
            }
            Ok(())
        })
        .or_fail()
}

#[gtest]
fn any_name_checks_without_panic_and_renames_pass() -> Result<()> {
    let loaded = unchecked("[path]\ncheck = [\"**\"]\nportable = []\nfiles = \"kebab\"\nfolders = \"pascal_acronyms\"\nends = { cs = { case = \"pascal_acronyms\", prefix = [\"i\"] }, \"spec.ts\" = \"camel\" }\nsigils = ['_(.+)', '\\[(.+)\\]']\n").or_fail()?;
    let naming = Naming::new(&loaded, PosRepo::parts_of_speech(), FileRepo::here()).or_fail()?;
    let name = vec(select(NAME_CHARS.as_slice()), 1..16_usize).prop_map(|chars| {
        let mut name = StrBuf::new();
        for ch in chars {
            name.push(ch);
        }
        name.take()
    });
    TestRunner::new(config())
        .run(&(name, any::<bool>()), |(name, folder)| {
            let first = name_check(&naming, &name, folder);
            verify_that!(name_check(&naming, &name, folder), eq(&first))?;
            if let Some(rename) = first.1 {
                let again = name_check(&naming, &rename, folder).0;
                verify_that!((&name, &rename, again), eq((&name, &rename, true)))?;
            }
            Ok(())
        })
        .or_fail()
}

#[gtest]
fn the_longest_end_picks_the_rule() -> Result<()> {
    let defaults_path = SettingsRepo::config().or_fail()?.path;
    let loaded = unchecked(
        "[path]\ncheck = [\"**\"]\nportable = []\nends = { \"spec.ts\" = \"camel\", ts = \"kebab\" }\n",
    )
    .or_fail()?;
    let naming = Naming::new(&loaded, PosRepo::parts_of_speech(), FileRepo::here()).or_fail()?;
    let camel = defaults_path.cases.get("camel").or_fail()?;
    let kebab = defaults_path.cases.get("kebab").or_fail()?;
    let words = name_words().prop_filter("two words", |words| words.len() > 1_usize);
    TestRunner::new(config())
        .run(&words, |words| {
            let all: Vec<&str> = words.iter().map(AsRef::as_ref).collect();
            let camel = Casing::render(&defaults_path, camel, &all).or_fail()?;
            let kebab = Casing::render(&defaults_path, kebab, &all).or_fail()?;
            for (stem, end, passes) in [
                (&camel, "spec.ts", true),
                (&kebab, "ts", true),
                (&kebab, "spec.ts", false),
                (&camel, "ts", false),
            ] {
                let mut file = StrBuf::new();
                write!(file, "{stem}.{end}").or_fail()?;
                let file = file.take();
                let passed = name_check(&naming, &file, false).0;
                verify_that!((&file, passed), eq((&file, passes)))?;
            }
            Ok(())
        })
        .or_fail()
}

#[gtest]
fn user_rules_and_deeper_paths_win() -> Result<()> {
    let defaults_path = SettingsRepo::config().or_fail()?.path;
    let loaded = unchecked("[path.preset.home]\nfiles = \"kebab\"\n[path.preset.home.in.src]\nfiles = \"kebab\"\n[path]\ncheck = [\"**\"]\nportable = []\npresets = [\"home\"]\nfiles = \"snake\"\n[path.in.\"src/deep\"]\nfiles = \"camel\"\n").or_fail()?;
    let naming = Naming::new(&loaded, PosRepo::parts_of_speech(), FileRepo::here()).or_fail()?;
    let words = name_words().prop_filter("two words", |words| words.len() > 1_usize);
    TestRunner::new(config())
        .run(&words, |words| {
            let all: Vec<&str> = words.iter().map(AsRef::as_ref).collect();
            for (folder, case, passes) in [
                ("", "snake", true),
                ("", "kebab", false),
                ("src/", "snake", true),
                ("src/", "kebab", false),
                ("src/deep/", "camel", true),
                ("src/deep/", "snake", false),
            ] {
                let stem = Casing::render(
                    &defaults_path,
                    defaults_path.cases.get(case).or_fail()?,
                    &all,
                )
                .or_fail()?;
                let mut file = StrBuf::new();
                write!(file, "{folder}{stem}.md").or_fail()?;
                let file = file.take();
                let passed = name_check(&naming, &file, false).0;
                verify_that!((&file, passed), eq((&file, passes)))?;
            }
            Ok(())
        })
        .or_fail()
}

#[gtest]
fn clashes_do_not_depend_on_name_order() -> Result<()> {
    let loaded = unchecked("[path]\ncheck = [\"**\"]\n").or_fail()?;
    let naming = Naming::new(&loaded, PosRepo::parts_of_speech(), FileRepo::here()).or_fail()?;
    let name = vec(select(NAME_CHARS.as_slice()), 1..4_usize).prop_map(|chars| {
        let mut name = StrBuf::new();
        for ch in chars {
            name.push(ch);
        }
        name.take()
    });
    let input = (vec(name, 0..12_usize), any::<usize>());
    TestRunner::new(config())
        .run(&input, |(names, turn)| {
            let mut found: Vec<(FilePath, bool)> = names
                .iter()
                .map(|text| (FilePath::from(text.as_ref()), false))
                .collect();
            let first = clash_lines(&naming, &found)?;
            found.reverse();
            if let Some(at) = turn.checked_rem(found.len()) {
                found.rotate_left(at);
            }
            verify_that!(clash_lines(&naming, &found)?, eq(&first))?;
            Ok(())
        })
        .or_fail()
}

#[gtest]
fn every_reserved_stem_fails_in_any_case_and_end() -> Result<()> {
    let loaded = unchecked("[path]\ncheck = [\"**\"]\n").or_fail()?;
    let naming = Naming::new(&loaded, PosRepo::parts_of_speech(), FileRepo::here()).or_fail()?;
    let stems: Vec<Str> = loaded
        .path
        .limits
        .reserved
        .iter()
        .map(|stem| Str::from(stem.as_ref()))
        .collect();
    let input = (
        select(stems),
        vec(any::<bool>(), 4_usize),
        select(vec!["", ".c", ".tar.gz", ".md", "."]),
    );
    TestRunner::new(config())
        .run(&input, |(stem, upper, end)| {
            let mut name = StrBuf::new();
            for (ch, up) in stem.chars().zip(upper.iter().cycle()) {
                name.push(if *up { ch.to_ascii_uppercase() } else { ch });
            }
            name.push_str(end);
            let name = name.take();
            let (passed, _rename) = name_check(&naming, &name, false);
            verify_that!((&name, passed), eq((&name, false)))?;
            Ok(())
        })
        .or_fail()
}

#[gtest]
fn word_kinds_match_the_table() -> Result<()> {
    let pos: HashMap<&str, &str> = PosLookup(PosRepo::parts_of_speech()).entries().collect();
    let defaults = SettingsRepo::config().or_fail()?.path;
    let mut words: Vec<&'static str> = pos.keys().copied().collect();
    words.sort_unstable();
    let words: &'static [&'static str] = words.leak();
    let shorts: Vec<Str> = defaults
        .short_words
        .keys()
        .map(|word| Str::from(word.as_ref()))
        .collect();
    let mut kinds: Vec<Str> = defaults
        .kind_letters
        .keys()
        .map(|kind| Str::from(kind.as_ref()))
        .collect();
    kinds.sort();
    let word = prop_oneof![
        select(words).prop_map(Str::from),
        select(shorts),
        (
            select(words),
            select(vec![
                "able", "ible", "ly", "ily", "ally", "ed", "ing", "er", "or"
            ])
        )
            .prop_map(|(head, tail)| {
                let mut word = StrBuf::new();
                word.push_str(head);
                word.push_str(tail);
                word.take()
            }),
        "[a-z]{1,9}".prop_map(|word| Str::from(word.as_str())),
    ];
    let mut configs = Vec::with_capacity(usize::MIN);
    for kind in &kinds {
        let mut text = StrBuf::new();
        write!(
            text,
            "[path]\ncheck = [\"**\"]\nportable = []\nfiles = [{{ case = \"flat\", last = [\"{kind}\"] }}]\n"
        )
        .or_fail()?;
        configs.push((kind, true, unchecked(&text.take()).or_fail()?));
        let mut global = StrBuf::new();
        global
            .push_str("[path]\ncheck = [\"**\"]\nportable = []\nfiles = \"flat\"\nword_kinds = [");
        for other in kinds.iter().filter(|other| *other != kind) {
            write!(global, "\"{other}\", ").or_fail()?;
        }
        global.push_str("]\n");
        configs.push((kind, false, unchecked(&global.take()).or_fail()?));
    }
    TestRunner::new(config())
        .run(&word, |word| {
            let found = oracle_kinds(&defaults, &pos, &word);
            for (kind, only, loaded) in &configs {
                let naming =
                    Naming::new(loaded, PosRepo::parts_of_speech(), FileRepo::here()).or_fail()?;
                let (passed, _rename) = name_check(&naming, &word, false);
                let want = if *only {
                    found.iter().all(|have| have == *kind)
                } else {
                    !found.contains(kind)
                };
                verify_that!((&word, kind, only, passed), eq((&word, kind, only, want)))?;
            }
            Ok(())
        })
        .or_fail()
}

#[gtest]
fn rust_modules_end_in_a_word_that_is_not_plural() -> Result<()> {
    let pos: HashMap<&str, &str> = PosLookup(PosRepo::parts_of_speech()).entries().collect();
    let defaults = SettingsRepo::config().or_fail()?.path;
    let mut words: Vec<&'static str> = pos.keys().copied().collect();
    words.sort_unstable();
    let words: &'static [&'static str] = words.leak();
    let loaded =
        unchecked("[path]\ncheck = [\"**\"]\nportable = []\npresets = [\"rust\"]\n").or_fail()?;
    let skipped: Vec<Str> = defaults
        .preset
        .get(loaded.path.presets.first().or_fail()?)
        .or_fail()?
        .paths
        .iter()
        .filter(|(path, _scope)| path.as_ref() == "src")
        .flat_map(|(_path, scope)| scope.skip.iter().map(|skip| Str::from(skip.as_ref())))
        .collect();
    let word = prop_oneof![
        select(words).prop_map(Str::from),
        "[a-z]{1,9}".prop_map(|word| Str::from(word.as_str())),
    ];
    TestRunner::new(config())
        .run(&vec(word, 1..4_usize), |parts| {
            let name = joined(&parts, "_");
            let last = parts.last().or_fail()?;
            let plain = !oracle_kinds(&defaults, &pos, last).contains(&Str::from("plural"));
            let mut file = StrBuf::new();
            write!(file, "src/{name}.rs").or_fail()?;
            let mut folder = StrBuf::new();
            write!(folder, "src/{name}").or_fail()?;
            let mut base = StrBuf::new();
            write!(base, "{name}.rs").or_fail()?;
            let skips = |entry: &str| skipped.iter().any(|skip| skip.as_ref() == entry);
            let want = (plain || skips(&base.take()), plain || skips(&name));
            let mut kept = StrBuf::new();
            write!(kept, "src/{name}/kept.rs").or_fail()?;
            let mut naming =
                Naming::new(&loaded, PosRepo::parts_of_speech(), FileRepo::here()).or_fail()?;
            naming.hold(&[(FilePath::from(kept.take().as_ref()), false)]);
            let (file_passed, _file_rename) = name_check(&naming, &file.take(), false);
            let (folder_passed, _folder_rename) = name_check(&naming, &folder.take(), true);
            verify_that!(
                (&name, file_passed, folder_passed),
                eq((&name, want.0, want.1))
            )?;
            Ok(())
        })
        .or_fail()
}
