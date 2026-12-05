use core::cmp::Ordering;
use core::fmt::Write as _;

use jargonlint::{
    FilePath, Hit, Lint, Parsers, Set, SettingsRepo, Span, SpanKind, Str, StrBuf, SyllableRepo,
    Syntax, Tokenization,
};

use super::{Divergence, Divergences, Miss};

pub fn divergences() -> Option<Vec<Divergence>> {
    toml::from_str::<Divergences>(include_str!("../fixtures/divergences.toml"))
        .ok()
        .map(Divergences::into_list)
}

pub fn kind(name: &str) -> Option<Option<SpanKind>> {
    match name {
        "comment" => Some(Some(SpanKind::Comment)),
        "name" => Some(Some(SpanKind::Name)),
        "quoted" => Some(Some(SpanKind::Quoted)),
        "text" => Some(Some(SpanKind::Text)),
        "none" => Some(None),
        _ => None,
    }
}

pub fn language<'lint>(lint: &'lint Lint, path: &str, text: &str) -> Option<&'lint str> {
    let syntax = &lint.rules.syntax;
    let tools = text
        .lines()
        .next()
        .and_then(|line| line.strip_prefix(syntax.shebang.as_ref()))
        .into_iter()
        .flat_map(str::split_whitespace)
        .filter_map(|word| word.rsplit('/').next())
        .collect::<Vec<_>>();
    Parsers::language(&FilePath::from(path), &tools, syntax)
}

fn lint(parsers: Parsers) -> Option<Lint> {
    Some(Lint {
        dictionary: SyllableRepo::dictionary(),
        skip_words_shorter_than: 1,
        skip_words_longer_than: usize::MAX,
        grade_rules: None,
        parsers,
        rules: SettingsRepo::rules().ok()?,
        cut_quotes_longer_than: usize::MAX,
        symbols: Set::new(),
        syntax: Syntax {
            check: vec![SpanKind::Comment, SpanKind::Name, SpanKind::Quoted],
            grade: Vec::new(),
        },
        words: Set::new(),
    })
}

pub fn lints() -> Option<[Lint; 2]> {
    Some([lint(Parsers::default())?, lint(Parsers::oracle())?])
}

pub const fn name(kind: Option<SpanKind>) -> &'static str {
    match kind {
        Some(SpanKind::Comment) => "comment",
        Some(SpanKind::Name) => "name",
        Some(SpanKind::Quoted) => "quoted",
        Some(SpanKind::Text) => "text",
        None => "none",
    }
}

pub fn proven(language: &str) -> Option<Set<Miss>> {
    divergences()?
        .into_iter()
        .filter(|each| each.language() == language)
        .map(|each| each.miss())
        .collect()
}

pub fn shared(mine: &[Hit<'_>], theirs: &[Hit<'_>]) -> usize {
    let (mut left, mut right) = (mine, theirs);
    let mut same = 0;
    while let (Some((one, after_one)), Some((two, after_two))) =
        (left.split_first(), right.split_first())
    {
        match one.cmp(two) {
            Ordering::Less => left = after_one,
            Ordering::Greater => right = after_two,
            Ordering::Equal => {
                same += 1;
                (left, right) = (after_one, after_two);
            }
        }
    }
    same
}

pub fn span_words<'text>(
    lint: &'text Lint,
    text: &'text str,
    spans: &[Span],
) -> Vec<(usize, &'text str, Option<SpanKind>)> {
    let mut rest = spans;
    let mut found = Vec::new();
    for (line, number) in text.lines().zip(lint.rules.text.first_line..) {
        for (_col, piece) in Tokenization::words(&lint.rules.text, line) {
            let at = Str::offset(text, piece);
            while let Some((first, after)) = rest.split_first()
                && first.end <= at
            {
                rest = after;
            }
            let kind = rest
                .first()
                .filter(|span| span.start <= at)
                .map(|span| span.kind);
            found.push((number, piece, kind));
        }
    }
    found
}

pub fn where_is(path: &str, line: usize) -> Str {
    let mut out = StrBuf::new();
    let _written = write!(out, "{path}:{line}");
    out.take()
}

pub fn word_kinds<'text>(
    lint: &'text Lint,
    path: &str,
    text: &'text str,
) -> Vec<(usize, &'text str, Option<SpanKind>)> {
    let spans = lint
        .parsers
        .spans(&FilePath::from(path), text, &lint.rules.syntax);
    span_words(lint, text, &spans)
}
