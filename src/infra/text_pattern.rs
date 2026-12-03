use core::num::NonZeroUsize;
use core::{iter, mem};

use regex::{Captures, Regex};

use crate::models::{Paragraph, Sentence, Str, StrBuf, TextRules};

impl Paragraph {
    pub fn parse(text: &str, rules: &TextRules) -> Vec<Self> {
        let kept = strip_all(&rules.hide, text, rules);
        let mut found = Vec::new();
        let mut lines: Vec<(usize, Str)> = Vec::new();
        for (line, number) in kept.split(rules.newline).zip(rules.first_line..) {
            let heading = rules.heading.is_match(line);
            if heading || line.trim().is_empty() || rules.starts.is_match(line) {
                flush(&mut lines, &mut found, rules);
            }
            let plain = strip_all(&rules.markup, line, rules);
            if !plain.trim().is_empty() {
                lines.push((number, plain));
            }
            if heading {
                flush(&mut lines, &mut found, rules);
            }
        }
        flush(&mut lines, &mut found, rules);
        found
    }
}

impl Sentence {
    pub fn parse(text: &str, rules: &TextRules) -> Vec<Self> {
        let mut found = Vec::new();
        for paragraph in Paragraph::parse(text, rules) {
            split_paragraph(paragraph, &mut found, rules);
        }
        found
    }
}

#[derive(Debug)]
pub struct TextPattern(pub Regex);

impl TextPattern {
    pub fn find_iter<'text>(&self, text: &'text str) -> impl Iterator<Item = (usize, &'text str)> {
        self.0
            .find_iter(text)
            .map(|found| (found.start(), found.as_str()))
    }

    pub fn is_match(&self, text: &str) -> bool {
        self.0.is_match(text)
    }

    pub(crate) fn new(text: &str) -> Result<Self, regex::Error> {
        Regex::new(text).map(Self)
    }

    pub fn strip(&self, text: &str, rules: &TextRules) -> Str {
        let kept = self.0.replace_all(text, |found: &Captures<'_>| -> String {
            let mut out: String = found
                .iter()
                .skip(NonZeroUsize::MIN.get())
                .flatten()
                .map(|group| group.as_str())
                .collect();
            let lines = found.get(usize::MIN).map_or(usize::MIN, |whole| {
                whole.as_str().matches(rules.newline).count()
            });
            let kept_lines = out.matches(rules.newline).count();
            (kept_lines..lines).for_each(|_| out.push(rules.newline));
            out
        });
        Str::from(kept.as_ref())
    }
}

impl TextRules {
    pub fn words<'line>(&self, line: &'line str) -> impl Iterator<Item = (usize, &'line str)> {
        let mut col = self.first_col;
        let mut seen = usize::MIN;
        self.word.find_iter(line).flat_map(move |(start, token)| {
            col += line
                .get(seen..start)
                .map_or(usize::MIN, |gap| gap.chars().count());
            seen = start + token.len();
            let first = col;
            col += token.chars().count();
            let pieces = (!token.starts_with(self.escape)).then(|| case_pieces(token));
            pieces
                .into_iter()
                .flatten()
                .map(move |(offset, piece)| (first + offset, piece))
        })
    }
}

fn case_pieces(token: &str) -> impl Iterator<Item = (usize, &str)> {
    let mut rest = token;
    let mut col = usize::MIN;
    iter::from_fn(move || {
        if rest.is_empty() {
            return None;
        }
        let mut end = rest.len();
        let mut prev: Option<char> = None;
        let mut chars = rest.char_indices().peekable();
        while let Some((at, ch)) = chars.next() {
            let next = chars.peek().map(|&(_, after)| after);
            let edge = prev.is_some_and(|before| {
                (before.is_lowercase() && ch.is_uppercase())
                    || (before.is_uppercase()
                        && ch.is_uppercase()
                        && next.is_some_and(char::is_lowercase))
            });
            if edge {
                end = at;
                break;
            }
            prev = Some(ch);
        }
        let (piece, tail) = rest.split_at_checked(end)?;
        rest = tail;
        let start = col;
        col += piece.chars().count();
        Some((start, piece))
    })
}

fn flush(lines: &mut Vec<(usize, Str)>, found: &mut Vec<Paragraph>, rules: &TextRules) {
    if !lines.is_empty() {
        found.push(Paragraph(
            mem::take(lines)
                .into_iter()
                .map(|(line, text)| (line, one_line(&text, rules)))
                .collect(),
        ));
    }
}

fn one_line(text: &str, rules: &TextRules) -> Str {
    let mut out = StrBuf::new();
    for word in text.split_whitespace() {
        if !out.is_empty() {
            out.push(rules.joiner);
        }
        out.push_str(word);
    }
    out.take()
}

fn push_sentence(current: &mut StrBuf, line: usize, found: &mut Vec<Sentence>) {
    if current.as_str().chars().any(char::is_alphabetic) {
        found.push(Sentence {
            line,
            text: Str::from(current.as_str().trim()),
        });
    }
    current.clear();
}

fn split_paragraph(paragraph: Paragraph, found: &mut Vec<Sentence>, rules: &TextRules) {
    let mut current = StrBuf::new();
    let mut start = usize::MIN;
    for (line, text) in paragraph.0 {
        let mut chars = text.chars().peekable();
        while let Some(ch) = chars.next() {
            if current.is_empty() {
                if ch.is_whitespace() {
                    continue;
                }
                start = line;
            }
            current.push(ch);
            if rules.sentence_ends.contains(ch)
                && chars.peek().is_none_or(|next| next.is_whitespace())
            {
                push_sentence(&mut current, start, found);
            }
        }
        if !current.is_empty() {
            current.push(rules.joiner);
        }
    }
    push_sentence(&mut current, start, found);
}

fn strip_all(patterns: &[TextPattern], text: &str, rules: &TextRules) -> Str {
    patterns
        .iter()
        .fold(Str::from(text), |kept, pattern| pattern.strip(&kept, rules))
}
