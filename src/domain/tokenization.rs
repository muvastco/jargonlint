use crate::model::{Paragraph, Pattern, Sentence, Str, StrBuf, TextRuleSet};

#[derive(Debug)]
pub struct Tokenization;

impl Tokenization {
    pub fn paragraphs(text: &str, rules: &TextRuleSet) -> Vec<Paragraph> {
        let kept = Pattern::strip_all(&rules.hide, text, rules);
        let mut found = Vec::with_capacity(usize::MIN);
        let mut lines: Vec<(usize, Str)> = Vec::with_capacity(usize::MIN);
        for (line, number) in kept.split(rules.newline).zip(rules.first_line..) {
            if line.trim().is_empty() {
                flush(&mut lines, &mut found, rules);
            }
            let plain = Pattern::strip_all(&rules.markup, line, rules);
            if !plain.trim().is_empty() {
                lines.push((number, plain));
            }
        }
        flush(&mut lines, &mut found, rules);
        found
    }

    pub fn sentences(text: &str, rules: &TextRuleSet) -> Vec<Sentence> {
        let mut found = Vec::with_capacity(usize::MIN);
        for paragraph in Self::paragraphs(text, rules) {
            split_paragraph(paragraph, &mut found, rules);
        }
        found
    }

    pub fn words<'line>(
        rules: &'line TextRuleSet,
        line: &'line str,
    ) -> impl Iterator<Item = (usize, &'line str)> {
        let mut col = rules.first_col;
        let mut seen = usize::MIN;
        rules.word.find_iter(line).flat_map(move |(start, token)| {
            col += line
                .get(seen..start)
                .map_or(usize::MIN, |gap| gap.chars().count());
            seen = start + token.len();
            let first = col;
            col += token.chars().count();
            let pieces = (!token.starts_with(rules.escape)).then(|| case_pieces(token));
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
    (usize::MIN..).map_while(move |_step| {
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

fn flush(lines: &mut Vec<(usize, Str)>, found: &mut Vec<Paragraph>, rules: &TextRuleSet) {
    if !lines.is_empty() {
        found.push(Paragraph(
            lines
                .drain(..)
                .map(|(line, text)| (line, one_line(&text, rules)))
                .collect(),
        ));
    }
}

fn one_line(text: &str, rules: &TextRuleSet) -> Str {
    let mut out = StrBuf::with_capacity(text.len());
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

fn split_paragraph(paragraph: Paragraph, found: &mut Vec<Sentence>, rules: &TextRuleSet) {
    let longest = paragraph.0.iter().map(|(_line, text)| text.len()).sum();
    let mut current = StrBuf::with_capacity(longest);
    let mut start = usize::MIN;
    for (line, text) in paragraph.0 {
        let mut chars = text.chars().peekable();
        while let Some(mut ch) = chars.next() {
            if ch == rules.escape && chars.next_if(|next| next.is_alphabetic()).is_some() {
                ch = rules.joiner;
            }
            if current.is_empty() {
                if ch.is_whitespace() {
                    continue;
                }
                start = line;
            }
            current.push(ch);
            if rules.sentence_ends.contains(ch)
                && chars
                    .peek()
                    .is_none_or(|next| next.is_whitespace() || *next == rules.escape)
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
