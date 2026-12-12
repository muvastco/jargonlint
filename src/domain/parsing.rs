use crate::domain::Scan;
use crate::model::{
    AppError, Comment, CommentRuleSet, Embed, Lexeme, Lexer, Span, SpanKind, SyntaxRuleSet,
};
use crate::shared::{FilePath, Str, StrBuf};

#[derive(Debug)]
pub struct Parsing;

impl Parsing {
    pub fn code(
        lexer: &Lexer,
        text: &str,
        syntax: &SyntaxRuleSet,
        rules: &CommentRuleSet,
        found: &mut Vec<Str>,
    ) -> Vec<Embed> {
        let mut tokens = Vec::with_capacity(usize::MIN);
        let embeds = Self::walk(lexer, text, syntax, |start, end, index| {
            if lexer
                .tokens
                .get(index)
                .is_some_and(|name| !rules.tokens.contains_key(name))
            {
                tokens.push((start, end));
            }
        });
        let mut inside = vec![false; text.len()];
        for &place in embeds.iter().flat_map(|embed| &embed.places) {
            if let Some(flag) = inside.get_mut(place) {
                *flag = true;
            }
        }
        for (start, end) in tokens {
            let mut part = StrBuf::new();
            for (at, ch) in text.get(start..end).into_iter().flat_map(str::char_indices) {
                if !inside.get(start + at).is_some_and(|&flag| flag) {
                    part.push(ch);
                }
            }
            found.extend(
                part.as_str()
                    .split_whitespace()
                    .filter(|word| *word != rules.splice.as_ref())
                    .map(Str::from),
            );
        }
        embeds
    }

    pub fn comments(
        lexer: &Lexer,
        text: &str,
        syntax: &SyntaxRuleSet,
        rules: &CommentRuleSet,
        found: &mut Vec<Comment>,
    ) -> Vec<Embed> {
        Self::walk(lexer, text, syntax, |start, end, index| {
            if let Some(&token) = lexer
                .tokens
                .get(index)
                .and_then(|name| rules.tokens.get(name))
                && !text
                    .get(start..end)
                    .is_some_and(|body| lexer.keep.iter().any(|pattern| pattern.is_match(body)))
            {
                found.push(Comment { start, end, token });
            }
        })
    }

    fn embed(
        text: &str,
        start: usize,
        end: usize,
        holes: Vec<(usize, usize)>,
        language: Str,
        kind: Option<SpanKind>,
    ) -> Embed {
        let mut part = StrBuf::new();
        let mut places = Vec::with_capacity(usize::MIN);
        let mut from = start;
        for (hole_start, hole_end) in holes.into_iter().chain([(end, end)]) {
            if let Some(piece) = text.get(from..hole_start) {
                part.push_str(piece);
                places.extend(from..hole_start);
            }
            from = from.max(hole_end);
        }
        Embed {
            kind,
            language,
            places,
            text: part.take(),
        }
    }

    pub fn fill(marks: &mut [Option<SpanKind>], places: Vec<usize>, found: Vec<Option<SpanKind>>) {
        for (place, inner) in places.into_iter().zip(found) {
            if let Some(mark) = marks.get_mut(place)
                && inner.is_some()
            {
                *mark = inner;
            }
        }
    }

    pub fn language<'path>(
        path: &FilePath,
        text: &str,
        rules: &'path SyntaxRuleSet,
    ) -> AppError<Option<&'path str>> {
        let tools = || {
            text.lines()
                .next()
                .and_then(|line| line.strip_prefix(rules.shebang.as_ref()))
                .into_iter()
                .flat_map(str::split_whitespace)
                .filter_map(FilePath::base)
        };
        let ends = path.ends();
        let first = ends.is_empty().then(tools).into_iter().flatten();
        let last = (!ends.is_empty()).then(tools).into_iter().flatten();
        for key in first
            .chain(path.name())
            .chain(ends)
            .chain(last)
            .chain([rules.default.as_ref()])
        {
            let key = Str::lowercase(key);
            for sniff in rules.sniff.get(key.as_ref()).into_iter().flatten() {
                let unless = match &sniff.unless {
                    Some(unless) => unless.finds(text)?,
                    None => false,
                };
                if sniff.find.finds(text)? && !unless {
                    return Ok(Some(sniff.parser.as_ref()));
                }
            }
            if let Some(parser) = rules.files.get(key.as_ref()) {
                return Ok(Some(parser.as_ref()));
            }
        }
        Ok(None)
    }

    pub fn lex<'run>(
        lexer: &'run Lexer,
        text: &'run str,
        rules: &'run SyntaxRuleSet,
    ) -> Vec<Lexeme> {
        Scan::new(lexer, text, rules).run()
    }

    pub fn marks(
        lexer: &Lexer,
        text: &str,
        rules: &SyntaxRuleSet,
        marks: &mut [Option<SpanKind>],
    ) -> Vec<Embed> {
        Self::walk(lexer, text, rules, |start, end, index| {
            if let Some(bytes) = marks.get_mut(start..end) {
                bytes.fill(lexer.kinds.get(index).copied());
            }
        })
    }

    pub fn place(places: &[usize], inner: Vec<Comment>, found: &mut Vec<Comment>) {
        for comment in inner {
            let mut run: Option<(usize, usize)> = None;
            let Some(bytes) = places.get(comment.start..comment.end) else {
                continue;
            };
            for &at in bytes {
                match run {
                    Some((start, end)) if end == at => run = Some((start, at + usize::from(true))),
                    Some((start, end)) => {
                        found.push(Comment {
                            start,
                            end,
                            ..comment
                        });
                        run = Some((at, at + usize::from(true)));
                    }
                    None => run = Some((at, at + usize::from(true))),
                }
            }
            if let Some((start, end)) = run {
                found.push(Comment {
                    start,
                    end,
                    ..comment
                });
            }
        }
    }

    pub fn spans(marks: &[Option<SpanKind>], text: &str) -> Vec<Span> {
        let mut spans: Vec<Span> = Vec::with_capacity(usize::MIN);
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

    fn walk(
        lexer: &Lexer,
        text: &str,
        rules: &SyntaxRuleSet,
        mut token: impl FnMut(usize, usize, usize),
    ) -> Vec<Embed> {
        if let Some(require) = &lexer.require
            && require.find_at(text, usize::MIN).is_none()
        {
            return Vec::with_capacity(usize::MIN);
        }
        let mut embeds = Vec::with_capacity(usize::MIN);
        for lexeme in Self::lex(lexer, text, rules) {
            match lexeme {
                Lexeme::Token { start, end, index } => token(start, end, index),
                Lexeme::Embed {
                    start,
                    end,
                    holes,
                    language,
                    token: outer,
                } => embeds.push(Self::embed(
                    text,
                    start,
                    end,
                    holes,
                    language,
                    outer.and_then(|index| lexer.kinds.get(index).copied()),
                )),
            }
        }
        embeds
    }
}
