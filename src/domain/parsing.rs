use crate::domain::Scan;
use crate::models::{FilePath, Lexeme, Lexer, Parsers, Span, SpanKind, Str, StrBuf, SyntaxRules};

#[derive(Debug)]
pub struct Parsing;

impl Parsing {
    pub fn language<'path>(
        path: &FilePath,
        text: &str,
        rules: &'path SyntaxRules,
    ) -> Option<&'path str> {
        let tools = text
            .lines()
            .next()
            .and_then(|line| line.strip_prefix(rules.shebang.as_ref()))
            .into_iter()
            .flat_map(str::split_whitespace)
            .filter_map(FilePath::base);
        [path.name(), path.extension()]
            .into_iter()
            .flatten()
            .chain(tools)
            .chain([rules.default.as_ref()])
            .find_map(|key| {
                let key = Str::lowercase(key);
                rules
                    .sniff
                    .get(key.as_ref())
                    .and_then(|tests| {
                        tests
                            .iter()
                            .find(|(find, _parser)| find.find_at(text, usize::MIN).is_some())
                    })
                    .map(|(_find, parser)| parser)
                    .or_else(|| rules.files.get(key.as_ref()))
            })
            .map(AsRef::as_ref)
    }

    pub fn lex<'run>(lexer: &'run Lexer, text: &'run str, rules: &'run SyntaxRules) -> Vec<Lexeme> {
        Scan::new(lexer, text, rules).run()
    }

    fn marks(
        parsers: &Parsers,
        lexer: &Lexer,
        text: &str,
        rules: &SyntaxRules,
        marks: &mut [Option<SpanKind>],
        depth: usize,
    ) -> Option<()> {
        if let Some(require) = &lexer.require
            && require.find_at(text, usize::MIN).is_none()
        {
            return None;
        }
        for lexeme in Self::lex(lexer, text, rules) {
            match lexeme {
                Lexeme::Token { start, end, index } => {
                    if let Some(bytes) = marks.get_mut(start..end) {
                        bytes.fill(lexer.kinds.get(index).copied());
                    }
                }
                Lexeme::Embed {
                    start,
                    end,
                    holes,
                    language,
                } => {
                    let mut part = StrBuf::new();
                    let mut places = Vec::new();
                    let mut from = start;
                    for (hole_start, hole_end) in holes.into_iter().chain([(end, end)]) {
                        if let Some(piece) = text.get(from..hole_start) {
                            part.push_str(piece);
                            places.extend(from..hole_start);
                        }
                        from = from.max(hole_end);
                    }
                    if let Some(next) = depth.checked_sub(usize::from(true))
                        && let Some(inner) = parsers.fetch(&language, rules)
                    {
                        let part = part.take();
                        let mut found = vec![None; part.len()];
                        let _unused: Option<()> =
                            Self::marks(parsers, inner, &part, rules, &mut found, next);
                        for (place, inner_mark) in places.into_iter().zip(found) {
                            if let Some(mark) = marks.get_mut(place)
                                && inner_mark.is_some()
                            {
                                *mark = inner_mark;
                            }
                        }
                    }
                }
            }
        }
        Some(())
    }

    pub fn spans(parsers: &Parsers, path: &FilePath, text: &str, rules: &SyntaxRules) -> Vec<Span> {
        let Some(marks) = Self::language(path, text, rules)
            .and_then(|language| parsers.fetch(language, rules))
            .and_then(|lexer| {
                let mut marks = vec![None; text.len()];
                Self::marks(parsers, lexer, text, rules, &mut marks, rules.depth)?;
                Some(marks)
            })
        else {
            return Vec::new();
        };
        let mut spans: Vec<Span> = Vec::new();
        let mut at = usize::MIN;
        for run in marks.chunk_by(|left, right| left == right) {
            let (start, end) = (at, at + run.len());
            at = end;
            let Some(&Some(kind)) = run.first() else {
                continue;
            };
            match spans.last_mut() {
                Some(last)
                    if last.kind == kind
                        && text
                            .get(last.end..start)
                            .is_some_and(|gap| gap.trim().is_empty()) =>
                {
                    last.end = end;
                }
                _ => spans.push(Span { start, end, kind }),
            }
        }
        for span in &mut spans {
            if span.kind == SpanKind::Quoted
                && let Some(quoted) = text.get(span.start..span.end)
            {
                let inner = quoted.trim_matches(|ch: char| ch.is_ascii_punctuation());
                span.start += Str::offset(quoted, inner);
                span.end = span.start + inner.len();
            }
        }
        spans.retain(|span| span.start < span.end);
        spans
    }
}
