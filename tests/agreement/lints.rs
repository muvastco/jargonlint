use core::fmt::Write as _;

use jargonlint::{
    FilePath, Lint, Memo, ParseService, Parsing, Set, SettingsRepo, Span, SpanKind, Str, StrBuf,
    SyllableRepo, Syntax, Tokenization, Traversal,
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
    Parsing::language(&FilePath::from(path), text, &lint.rules.syntax)
        .ok()
        .flatten()
}

pub fn lint() -> Option<Lint> {
    let rules = SettingsRepo::rules().ok()?;
    Some(Lint {
        name_pick: Traversal::new(&rules.files, &[], &[]).ok()?,
        text_pick: Traversal::new(&rules.files, &[], &[]).ok()?,
        dictionary: SyllableRepo::dictionary(),
        skip_words_shorter_than: 1,
        skip_words_longer_than: usize::MAX,
        grade_rules: None,
        keep: Vec::with_capacity(usize::MIN),
        rules,
        strip: Vec::with_capacity(usize::MIN),
        cut_quotes_longer_than: usize::MAX,
        symbols: Set::new(),
        syntax: Syntax {
            check: vec![SpanKind::Comment, SpanKind::Name, SpanKind::Quoted],
            gap_kinds: vec![SpanKind::Text],
            grade: Vec::with_capacity(usize::MIN),
            join: vec![SpanKind::Inline],
        },
        terms: None,
        words: Set::new(),
    })
}

pub const fn name(kind: Option<SpanKind>) -> &'static str {
    match kind {
        Some(SpanKind::Comment) => "comment",
        Some(SpanKind::Name) => "name",
        Some(SpanKind::Quoted) => "quoted",
        Some(SpanKind::Text) => "text",
        Some(SpanKind::Inline | SpanKind::Skip) | None => "none",
    }
}

pub fn proven(language: &str) -> Option<Set<Miss>> {
    divergences()?
        .into_iter()
        .filter(|each| each.language() == language)
        .map(|each| each.miss())
        .collect()
}

pub fn span_words<'text>(
    lint: &'text Lint,
    text: &'text str,
    spans: &[Span],
) -> Vec<(usize, &'text str, Option<SpanKind>)> {
    let mut rest = spans;
    let mut found = Vec::with_capacity(usize::MIN);
    for (line, number) in text.lines().zip(lint.rules.words.first_line..) {
        for (_col, piece) in Tokenization::words(&lint.rules.words, line) {
            let at = Str::offset(text, piece);
            while let Some((first, after)) = rest.split_first()
                && first.end <= at
            {
                rest = after;
            }
            let kind = rest
                .first()
                .filter(|span| span.start <= at)
                .map(|span| span.kind)
                .filter(|kind| !matches!(kind, SpanKind::Inline | SpanKind::Skip));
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
) -> Option<Vec<(usize, &'text str, Option<SpanKind>)>> {
    let spans = ParseService::spans(
        &Memo::default(),
        &FilePath::from(path),
        text,
        &lint.rules.syntax,
    )
    .ok()?;
    Some(span_words(lint, text, &spans))
}
