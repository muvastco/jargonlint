pub mod agreement;

use core::fmt::Write as _;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;

use googletest::prelude::*;
use jargonlint::{
    Config, Deserialization, FilePath, GradeRuleSet, Hit, Lint, LintService, Memo, Num,
    ParseService, Problem, Set, SettingsRepo, Source, SpanKind, Str, StrBuf, StripService,
    StripTarget, SyllableRepo, Traversal,
};

use crate::agreement::fixtures;

const CANARY: &str = "Bold kites never fly low, and owls do not sleep today.";
const GRADED: [SpanKind; 3] = [SpanKind::Comment, SpanKind::Quoted, SpanKind::Text];
const PLAIN: &str = "Bold kites never fly low and owls do not sleep today";
const SITE: &str = "zork";
const SYMBOL: (&str, &str) = ("kites", "k\u{ed}tes");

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
    fn fail(&mut self, property: &'static str, site: &Site<'_>) -> Result<()> {
        let mut name = StrBuf::new();
        write!(name, "{}@{}", site.path, site.at).or_fail()?;
        self.failed.entry(property).or_default().push(name.take());
        Ok(())
    }

    fn report(&self) -> Result<Str> {
        let mut out = StrBuf::new();
        for (property, sites) in &self.failed {
            writeln!(out, "{property}: {} sites", sites.len()).or_fail()?;
            for site in sites {
                writeln!(out, "  {site}").or_fail()?;
            }
        }
        Ok(out.take())
    }
}

struct Placed {
    text: Str,
    at: usize,
    canary: &'static str,
}

struct Site<'fixture> {
    path: &'fixture str,
    text: &'fixture str,
    at: usize,
    kind: SpanKind,
    token: bool,
}

fn canary_words(placed: &Placed, lint: &Lint) -> Result<BTreeSet<(usize, usize, Str)>> {
    let mut found = Vec::with_capacity(usize::MIN);
    let mut offset = usize::MIN;
    for word in placed.canary.split([' ', ',', '.']) {
        if word.is_empty() {
            offset += 1;
            continue;
        }
        let (row, col) = spot(&placed.text, placed.at + offset, lint)?;
        found.push((row, col, Str::lowercase(word)));
        offset += word.len() + 1;
    }
    Ok(found.into_iter().collect())
}

fn check_site(
    lints: &Lints,
    lexers: &Memo<jargonlint::Lexer>,
    site: &Site<'_>,
    matrix: &mut Matrix,
) -> Result<()> {
    let strict = &lints.strict;
    let Some(placed) = fitted(strict, lexers, site)? else {
        return if site.token {
            Ok(())
        } else {
            matrix.fail("parse", site)
        };
    };
    let found = hits(strict, lexers, site.path, &placed.text)?;
    for property in ["sentence", "max_words", "max_negative_words"] {
        if !found.iter().any(|hit| {
            sentence_of(hit).is_some_and(|(limit, text)| limit == property && holds(text))
        }) {
            matrix.fail(property, site)?;
        }
    }
    let want = canary_words(&placed, strict)?;
    if !want.is_subset(&word_hits(&found)) {
        matrix.fail("words", site)?;
    }
    let quiet = hits(&lints.allowed, lexers, site.path, &placed.text)?;
    if !word_hits(&quiet).is_disjoint(&want)
        || quiet
            .iter()
            .any(|hit| sentence_of(hit).is_some_and(|(_limit, text)| holds(text)))
    {
        matrix.fail("words.allowed", site)?;
    }
    let off = lints.off.get(&site.kind).or_fail()?;
    let silent = hits(off, lexers, site.path, &placed.text)?;
    if !word_hits(&silent).is_disjoint(&want)
        || silent
            .iter()
            .any(|hit| sentence_of(hit).is_some_and(|(_limit, text)| holds(text)))
    {
        matrix.fail(kind_name(site.kind), site)?;
    }
    let (head, tail) = placed.canary.split_once(SYMBOL.0).or_fail()?;
    let mut text = StrBuf::new();
    text.push_str(placed.text.get(..placed.at).or_fail()?);
    text.push_str(head);
    text.push_str(SYMBOL.1);
    text.push_str(tail);
    text.push_str(
        placed
            .text
            .get(placed.at + placed.canary.len()..)
            .or_fail()?,
    );
    let (row, col) = spot(text.as_str(), placed.at + head.len() + 1, strict)?;
    let symbols = hits(strict, lexers, site.path, text.as_str())?;
    if !symbols
        .iter()
        .any(|hit| matches!(hit.problem, Problem::Symbol(_)) && (hit.line, hit.col) == (row, col))
    {
        matrix.fail("symbols", site)?;
    }
    if site.kind == SpanKind::Comment {
        let path = FilePath::from(site.path);
        let cuts = LintService::cuts(&lints.strip, lexers, &path, &placed.text).or_fail()?;
        let done =
            StripService::until_done(&lints.strip, lexers, &path, &placed.text, &cuts).or_fail()?;
        if done.is_none_or(|(_count, out)| out.contains(SYMBOL.0)) {
            matrix.fail("strip", site)?;
        }
    }
    Ok(())
}

fn config(text: &str) -> Result<Config> {
    Deserialization::layered(
        SettingsRepo::defaults(),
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
        for site in sites(&lints.strict, &lexers, name, &text)? {
            count += 1;
            check_site(&lints, &lexers, &site, &mut matrix)?;
        }
    }
    verify_that!(count, gt(usize::MIN))?;
    verify_that!(matrix.failed, is_empty()).failure_message(matrix.report()?.as_ref())
}

fn fitted(
    lint: &Lint,
    lexers: &Memo<jargonlint::Lexer>,
    site: &Site<'_>,
) -> Result<Option<Placed>> {
    let before = outside(
        lint,
        lexers,
        site.path,
        site.text,
        (site.at, site.at + SITE.len()),
    )?;
    let canaries: &[&'static str] = if site.token {
        &[PLAIN]
    } else {
        &[CANARY, PLAIN]
    };
    for &canary in canaries {
        let placed = place(site, canary)?;
        let after = outside(
            lint,
            lexers,
            site.path,
            &placed.text,
            (placed.at, placed.at + canary.len()),
        )?;
        let spans = ParseService::spans(
            lexers,
            &FilePath::from(site.path),
            &placed.text,
            &lint.rules.syntax,
        )
        .or_fail()?;
        let covered = canary.char_indices().all(|(offset, ch)| {
            let at = placed.at + offset;
            !ch.is_alphabetic()
                || spans
                    .iter()
                    .any(|span| GRADED.contains(&span.kind) && span.start <= at && at < span.end)
        });
        if after == before && (covered || !site.token) {
            return Ok(Some(placed));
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
    flat.as_str().contains(CANARY.trim_end_matches('.')) || flat.as_str().contains(PLAIN)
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
        lint.syntax.check.retain(|found| *found != kind);
        lint.syntax.grade.retain(|found| *found != kind);
        drop(off.insert(kind, lint));
    }
    let mut strip = strict()?;
    let config = config("[[comments.strip]]\ncheck = [\"**\"]\n")?;
    strip.keep = config.comments.keep;
    for target in config.comments.strip {
        strip.strip.push(StripTarget {
            files: Traversal::new(&strip.rules.files, &target.check, &target.skip).or_fail()?,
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
        ParseService::spans(lexers, &FilePath::from(path), text, &lint.rules.syntax).or_fail()?;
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

fn place(site: &Site<'_>, canary: &'static str) -> Result<Placed> {
    let mut text = StrBuf::new();
    text.push_str(site.text.get(..site.at).or_fail()?);
    text.push_str(canary);
    text.push_str(site.text.get(site.at + SITE.len()..).or_fail()?);
    Ok(Placed {
        text: text.take(),
        at: site.at,
        canary,
    })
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

fn sites<'fixture>(
    lint: &Lint,
    lexers: &Memo<jargonlint::Lexer>,
    path: &'fixture str,
    text: &'fixture str,
) -> Result<Vec<Site<'fixture>>> {
    let spans =
        ParseService::spans(lexers, &FilePath::from(path), text, &lint.rules.syntax).or_fail()?;
    let glue = |ch: char| ch.is_alphanumeric() || "_@/$".contains(ch);
    Ok(text
        .match_indices(SITE)
        .filter(|(at, _)| {
            let mut head = text.get(..*at).into_iter().flat_map(str::chars).rev();
            let mut tail = text.get(at + SITE.len()..).into_iter().flat_map(str::chars);
            let before = head.next();
            let after = tail.next();
            let joined = after.is_some_and(|ch| ".-:".contains(ch))
                && tail.next().is_some_and(char::is_alphanumeric);
            !before.is_some_and(|ch| glue(ch) || ".-".contains(ch))
                && !after.is_some_and(glue)
                && !joined
        })
        .filter_map(|(at, _)| {
            let span = spans
                .iter()
                .find(|span| span.start <= at && at + SITE.len() <= span.end)?;
            GRADED.contains(&span.kind).then_some(Site {
                path,
                text,
                at,
                kind: span.kind,
                token: span.kind != SpanKind::Text && span.end - span.start == SITE.len(),
            })
        })
        .collect())
}

fn spot(text: &str, at: usize, lint: &Lint) -> Result<(usize, usize)> {
    let head = text.get(..at).or_fail()?;
    let words = &lint.rules.words;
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

fn strict() -> Result<Lint> {
    let config = config("")?;
    let rules = SettingsRepo::rules().or_fail()?;
    Ok(Lint {
        name_pick: Traversal::new(&rules.files, &[], &[]).or_fail()?,
        text_pick: Traversal::new(&rules.files, &[], &[]).or_fail()?,
        dictionary: SyllableRepo::dictionary(),
        skip_words_shorter_than: 1,
        skip_words_longer_than: usize::MAX,
        grade_rules: Some(GradeRuleSet {
            include: Traversal::new(&rules.files, &[Str::from("**")], &[]).or_fail()?,
            max_file_bytes: usize::MAX,
            max_grade: Num::from(usize::MIN),
            max_negative_words: 1,
            max_words: PLAIN.split(' ').count() - 1,
            skip_sentences_shorter_than: 1,
            formulas_over_grade: 1,
        }),
        keep: Vec::with_capacity(usize::MIN),
        rules,
        strip: Vec::with_capacity(usize::MIN),
        cut_quotes_longer_than: usize::MAX,
        symbols: Set::new(),
        syntax: config.syntax,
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
