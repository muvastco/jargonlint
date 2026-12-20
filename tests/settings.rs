pub mod agreement;

use core::fmt::Write as _;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;

use googletest::prelude::*;
use jargonlint::{
    Config, Deserialization, FilePath, GradeRuleSet, Hit, Lint, LintService, Memo, Num,
    ParseService, PickTree, Problem, Set, SettingsRepo, Source, SpanKind, Str, StrBuf,
    StripService, StripTarget, SyllableRepo,
};

use crate::agreement::fixtures;

const GRADED: [SpanKind; 3] = [SpanKind::Comment, SpanKind::Quoted, SpanKind::Text];
const PLACE: &str = "zork";
const PLAIN: &str = "Bold men never fly low and the old cat did not run home";
const PROBE: &str = "Bold men never fly low, and the old cat did not run home.";
const SYMBOL: (&str, &str) = ("fly", "f\u{13e}y");

struct Built {
    text: Str,
    at: usize,
    probe: &'static str,
}

struct Lints {
    strict: Lint,
    allowed: Lint,
    off: BTreeMap<SpanKind, Lint>,
    strip: Lint,
}

#[derive(Default)]
struct Matrix {
    failed: BTreeMap<&'static str, Vec<Str>>,
}

impl Matrix {
    fn fail(&mut self, property: &'static str, place: &Place<'_>) -> Result<()> {
        let mut name = StrBuf::new();
        write!(name, "{}@{}", place.path, place.at).or_fail()?;
        self.failed.entry(property).or_default().push(name.take());
        Ok(())
    }

    fn report(&self) -> Result<Str> {
        let mut out = StrBuf::new();
        for (property, places) in &self.failed {
            writeln!(out, "{property}: {} places", places.len()).or_fail()?;
            for place in places {
                writeln!(out, "  {place}").or_fail()?;
            }
        }
        Ok(out.take())
    }
}

struct Place<'fixture> {
    path: &'fixture str,
    text: &'fixture str,
    at: usize,
    kind: SpanKind,
    token: bool,
}

fn build(place: &Place<'_>, probe: &'static str) -> Result<Built> {
    let mut text = StrBuf::new();
    text.push_str(place.text.get(..place.at).or_fail()?);
    text.push_str(probe);
    text.push_str(place.text.get(place.at + PLACE.len()..).or_fail()?);
    Ok(Built {
        text: text.take(),
        at: place.at,
        probe,
    })
}

fn check_place(
    lints: &Lints,
    lexers: &Memo<jargonlint::Lexer>,
    place: &Place<'_>,
    matrix: &mut Matrix,
) -> Result<()> {
    let strict = &lints.strict;
    let Some(built) = fit(strict, lexers, place)? else {
        return if place.token {
            Ok(())
        } else {
            matrix.fail("parse", place)
        };
    };
    let found = hits(strict, lexers, place.path, &built.text)?;
    for property in ["sentence", "max_words", "max_negative_words"] {
        if !found.iter().any(|hit| {
            sentence_of(hit).is_some_and(|(limit, text)| limit == property && holds(text))
        }) {
            matrix.fail(property, place)?;
        }
    }
    let want = probe_words(&built, strict)?;
    let found_words = word_hits(&found);
    if !want.iter().all(|word| found_words.contains(word)) {
        matrix.fail("words", place)?;
    }
    let quiet = hits(&lints.allowed, lexers, place.path, &built.text)?;
    let quiet_words = word_hits(&quiet);
    if want.iter().any(|word| quiet_words.contains(word))
        || quiet
            .iter()
            .any(|hit| sentence_of(hit).is_some_and(|(_limit, text)| holds(text)))
    {
        matrix.fail("words.common", place)?;
    }
    let off = lints.off.get(&place.kind).or_fail()?;
    let silent = hits(off, lexers, place.path, &built.text)?;
    let silent_words = word_hits(&silent);
    if want.iter().any(|word| silent_words.contains(word))
        || silent
            .iter()
            .any(|hit| sentence_of(hit).is_some_and(|(_limit, text)| holds(text)))
    {
        matrix.fail(kind_name(place.kind), place)?;
    }
    let (head, tail) = built.probe.split_once(SYMBOL.0).or_fail()?;
    let mut text = StrBuf::new();
    text.push_str(built.text.get(..built.at).or_fail()?);
    text.push_str(head);
    text.push_str(SYMBOL.1);
    text.push_str(tail);
    text.push_str(built.text.get(built.at + built.probe.len()..).or_fail()?);
    let (row, col) = point(text.as_str(), built.at + head.len() + 1, strict)?;
    let symbols = hits(strict, lexers, place.path, text.as_str())?;
    if !symbols
        .iter()
        .any(|hit| matches!(hit.problem, Problem::Symbol(_)) && (hit.line, hit.col) == (row, col))
    {
        matrix.fail("symbols", place)?;
    }
    if place.kind == SpanKind::Comment {
        let path = FilePath::from(place.path);
        let cuts = LintService::cuts(&lints.strip, lexers, &path, &built.text).or_fail()?;
        let done =
            StripService::until_done(&lints.strip, lexers, &path, &built.text, &cuts).or_fail()?;
        if done.is_none_or(|(_count, out)| out.contains(SYMBOL.0)) {
            matrix.fail("strip", place)?;
        }
    }
    Ok(())
}

fn config(text: &str) -> Result<Config> {
    Deserialization::layered(
        SettingsRepo::defaults(),
        &SettingsRepo::builtin().or_fail()?.files,
        Source {
            path: FilePath::from("jargonlint.toml"),
            text: Str::from(text),
        },
    )
    .map(|(config, _)| config)
    .or_fail()
}

#[gtest]
fn each_setting_applies_the_same_way_to_each_file_type() -> Result<()> {
    let lints = lints()?;
    let lexers = Memo::default();
    let mut matrix = Matrix::default();
    let mut count = usize::MIN;
    for (_parser, path) in fixtures().or_fail()? {
        let name = path.to_str().or_fail()?;
        let text = Str::from_utf8(fs::read(&path).or_fail()?).or_fail()?;
        for place in places(&lints.strict, &lexers, name, &text)? {
            count += 1;
            check_place(&lints, &lexers, &place, &mut matrix)?;
        }
    }
    verify_that!(count, gt(usize::MIN))?;
    verify_that!(matrix.failed, is_empty()).failure_message(matrix.report()?.as_ref())
}

fn fit(lint: &Lint, lexers: &Memo<jargonlint::Lexer>, place: &Place<'_>) -> Result<Option<Built>> {
    let before = outside(
        lint,
        lexers,
        place.path,
        place.text,
        (place.at, place.at + PLACE.len()),
    )?;
    let options: &[&'static str] = if place.token {
        &[PLAIN]
    } else {
        &[PROBE, PLAIN]
    };
    for &probe in options {
        let built = build(place, probe)?;
        let after = outside(
            lint,
            lexers,
            place.path,
            &built.text,
            (built.at, built.at + probe.len()),
        )?;
        let spans = ParseService::spans(
            lexers,
            &FilePath::from(place.path),
            &built.text,
            &lint.config.syntax,
        )
        .or_fail()?;
        let covered = probe.char_indices().all(|(offset, ch)| {
            let at = built.at + offset;
            !ch.is_alphabetic()
                || spans
                    .iter()
                    .any(|span| GRADED.contains(&span.kind) && span.start <= at && at < span.end)
        });
        if after == before && (covered || !place.token) {
            return Ok(Some(built));
        }
    }
    Ok(None)
}

fn hits<'lint>(
    lint: &'lint Lint,
    lexers: &Memo<jargonlint::Lexer>,
    path: &str,
    text: &str,
) -> Result<Vec<Hit<'lint>>> {
    Ok(LintService::check(lint, lexers, FilePath::from(path), text)
        .or_fail()?
        .hits)
}

fn holds(sentence: &str) -> bool {
    let mut flat = StrBuf::new();
    for piece in sentence.split_whitespace() {
        if !flat.is_empty() {
            flat.push(' ');
        }
        flat.push_str(piece);
    }
    flat.as_str().contains(PROBE.trim_end_matches('.')) || flat.as_str().contains(PLAIN)
}

fn kind_name(kind: SpanKind) -> &'static str {
    match kind {
        SpanKind::Comment => "comment",
        SpanKind::Quoted => "string",
        SpanKind::Inline | SpanKind::Name | SpanKind::Skip | SpanKind::Text => "text",
    }
}

fn lints() -> Result<Lints> {
    let mut allowed = strict()?;
    allowed.words = PLAIN.split(' ').map(Str::lowercase).collect();
    allowed
        .grade_rules
        .as_mut()
        .or_fail()?
        .skip_sentences_shorter_than = usize::MAX;
    let mut off = BTreeMap::new();
    for kind in GRADED {
        let mut lint = strict()?;
        lint.config.syntax.check.retain(|found| *found != kind);
        lint.config.syntax.grade.retain(|found| *found != kind);
        drop(off.insert(kind, lint));
    }
    let mut strip = strict()?;
    let config = config("[[comments.strip]]\ncheck = [\"**\"]\n")?;
    strip.config.comments.keep = config.comments.keep;
    for target in config.comments.strip {
        strip.strip.push(StripTarget {
            files: PickTree::new(&strip.config.files, &target.check, &target.skip).or_fail()?,
            keep: target.keep,
            place: target.place,
            kind: target.kind,
            form: target.form,
        });
    }
    Ok(Lints {
        strict: strict()?,
        allowed,
        off,
        strip,
    })
}

fn outside(
    lint: &Lint,
    lexers: &Memo<jargonlint::Lexer>,
    path: &str,
    text: &str,
    (from, to): (usize, usize),
) -> Result<Vec<(SpanKind, Str)>> {
    let spans =
        ParseService::spans(lexers, &FilePath::from(path), text, &lint.config.syntax).or_fail()?;
    spans
        .iter()
        .filter(|span| !GRADED.contains(&span.kind) && (span.end <= from || span.start >= to))
        .map(|span| {
            Ok((
                span.kind,
                Str::from(text.get(span.start..span.end).or_fail()?),
            ))
        })
        .collect()
}

fn places<'fixture>(
    lint: &Lint,
    lexers: &Memo<jargonlint::Lexer>,
    path: &'fixture str,
    text: &'fixture str,
) -> Result<Vec<Place<'fixture>>> {
    let spans =
        ParseService::spans(lexers, &FilePath::from(path), text, &lint.config.syntax).or_fail()?;
    let inner = |ch: char| ch.is_alphanumeric() || "_@/$".contains(ch);
    Ok(text
        .match_indices(PLACE)
        .filter(|(at, _)| {
            let mut head = text.get(..*at).into_iter().flat_map(str::chars).rev();
            let mut tail = text
                .get(at + PLACE.len()..)
                .into_iter()
                .flat_map(str::chars);
            let before = head.next();
            let after = tail.next();
            let joined = after.is_some_and(|ch| ".-:".contains(ch))
                && tail.next().is_some_and(char::is_alphanumeric);
            !before.is_some_and(|ch| inner(ch) || ".-".contains(ch))
                && !after.is_some_and(inner)
                && !joined
        })
        .filter_map(|(at, _)| {
            let span = spans
                .iter()
                .find(|span| span.start <= at && at + PLACE.len() <= span.end)?;
            GRADED.contains(&span.kind).then_some(Place {
                path,
                text,
                at,
                kind: span.kind,
                token: span.kind != SpanKind::Text && span.end - span.start == PLACE.len(),
            })
        })
        .collect())
}

fn point(text: &str, at: usize, lint: &Lint) -> Result<(usize, usize)> {
    let head = text.get(..at).or_fail()?;
    let words = &lint.config.words;
    Ok((
        words.first_line + head.matches(words.newline).count(),
        words.first_col
            + head
                .chars()
                .rev()
                .take_while(|&symbol| symbol != words.newline)
                .count(),
    ))
}

fn probe_words(built: &Built, lint: &Lint) -> Result<BTreeSet<(usize, usize, Str)>> {
    let mut found = Vec::with_capacity(usize::MIN);
    let mut offset = usize::MIN;
    for word in built.probe.split([' ', ',', '.']) {
        if word.is_empty() {
            offset += 1;
            continue;
        }
        let (row, col) = point(&built.text, built.at + offset, lint)?;
        found.push((row, col, Str::lowercase(word)));
        offset += word.len() + 1;
    }
    Ok(found.into_iter().collect())
}

fn sentence_of<'hit>(hit: &'hit Hit<'_>) -> Option<(&'static str, &'hit str)> {
    if let Problem::Grade {
        mean: _mean,
        over: _over,
        formulas: _formulas,
        limit: _limit,
        sentence,
    } = &hit.problem
    {
        return Some(("sentence", sentence));
    }
    if let Problem::Long {
        words: _words,
        limit: _limit,
        sentence,
    } = &hit.problem
    {
        return Some(("max_words", sentence));
    }
    if let Problem::NegativeWords {
        count: _count,
        limit: _limit,
        sentence,
    } = &hit.problem
    {
        return Some(("max_negative_words", sentence));
    }
    None
}

fn strict() -> Result<Lint> {
    let mut config = config("")?;
    config.words.skip_shorter_than = 1;
    config.words.skip_longer_than = usize::MAX;
    config.comments.keep = Vec::with_capacity(usize::MIN);
    config.output.cut_quotes_longer_than = usize::MAX;
    Ok(Lint {
        name_pick: PickTree::new(&config.files, &[], &[]).or_fail()?,
        text_pick: PickTree::new(&config.files, &[], &[]).or_fail()?,
        symbol_pick: PickTree::new(&config.files, &[Str::from("**")], &[]).or_fail()?,
        dictionary: SyllableRepo::dictionary(),
        grade_rules: Some(GradeRuleSet {
            include: PickTree::new(&config.files, &[Str::from("**")], &[]).or_fail()?,
            max_file_bytes: usize::MAX,
            max_grade: Num::from(usize::MIN),
            max_negative_words: 1,
            max_words: PLAIN.split(' ').count() - 1,
            skip_sentences_shorter_than: 1,
            formulas_over_grade: 1,
        }),
        config,
        strip: Vec::with_capacity(usize::MIN),
        symbols: Set::new(),
        terms: None,
        words: Set::new(),
    })
}

fn word_hits(found: &[Hit<'_>]) -> BTreeSet<(usize, usize, Str)> {
    found
        .iter()
        .filter_map(|hit| {
            if let Problem::UnknownWord { word, kind: _kind } = &hit.problem {
                Some((hit.line, hit.col, Str::from(word.as_ref())))
            } else {
                None
            }
        })
        .collect()
}
