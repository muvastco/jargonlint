use crate::model::{Paragraph, Sentence, WordConfig};
use crate::shared::{Pattern, Str, StrBuf};

#[derive(Debug)]
pub struct Tokenization;

impl Tokenization {
    pub fn paragraphs(body: &str, from: &[usize], words: &WordConfig) -> Vec<Paragraph> {
        let (kept, map) = Pattern::strip_all(&words.hide, body, from, words);
        let mut found = Vec::with_capacity(usize::MIN);
        let mut current = (StrBuf::new(), Vec::with_capacity(usize::MIN));
        let mut at = usize::MIN;
        for line in kept.split(words.newline) {
            let start = at;
            at += line.len() + words.newline.len_utf8();
            let Some(line_map) = map.get(start..start + line.len()) else {
                continue;
            };
            if line.trim().is_empty() {
                flush(&mut current, &mut found);
            }
            let (plain, plain_map) = Pattern::strip_all(&words.markup, line, line_map, words);
            one_line(&plain, &plain_map, &mut current, words);
        }
        flush(&mut current, &mut found);
        found
    }

    pub fn sentences(text: &str, words: &WordConfig) -> Vec<Sentence> {
        let from: Vec<usize> = (usize::MIN..text.len()).collect();
        Self::split(text, &from, text, words)
    }

    pub fn split(body: &str, from: &[usize], raw: &str, words: &WordConfig) -> Vec<Sentence> {
        let mut starts = Vec::with_capacity(usize::MIN);
        for paragraph in Self::paragraphs(body, from, words) {
            split_paragraph(&paragraph, &mut starts, words);
        }
        let (mut seen, mut line, mut line_start) = (usize::MIN, words.first_line, usize::MIN);
        starts
            .into_iter()
            .map(|(at, text)| {
                if let Some(gap) = raw.get(seen..at) {
                    line += gap.matches(words.newline).count();
                    if let Some(last) = gap.rfind(words.newline) {
                        line_start = seen + last + words.newline.len_utf8();
                    }
                    seen = at;
                }
                let col = words.first_col
                    + raw
                        .get(line_start..at)
                        .map_or(usize::MIN, |head| head.chars().count());
                Sentence { col, line, text }
            })
            .collect()
    }

    pub fn words<'config, 'line>(
        config: &'config WordConfig,
        line: &'line str,
    ) -> impl Iterator<Item = (usize, &'line str)> + use<'config, 'line> {
        let mut col = config.first_col;
        let mut seen = usize::MIN;
        let skipped: Vec<(usize, usize)> = config
            .skip
            .iter()
            .flat_map(|pattern| pattern.find_iter(line))
            .map(|(start, found)| (start, start + found.len()))
            .collect();
        config.word.find_iter(line).flat_map(move |(start, token)| {
            col += line
                .get(seen..start)
                .map_or(usize::MIN, |gap| gap.chars().count());
            seen = start + token.len();
            let first = col;
            col += token.chars().count();
            let pieces = (!token.starts_with(config.escape)
                && !skipped
                    .iter()
                    .any(|&(from, to)| from <= start && start < to))
            .then(|| case_pieces(token));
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

fn flush((text, from): &mut (StrBuf, Vec<usize>), found: &mut Vec<Paragraph>) {
    if !text.is_empty() {
        found.push(Paragraph {
            from: from.split_off(usize::MIN),
            text: text.take(),
        });
    }
}

fn one_line(text: &str, from: &[usize], (out, map): &mut (StrBuf, Vec<usize>), words: &WordConfig) {
    for word in text.split_whitespace() {
        let start = Str::offset(text, word);
        let Some(word_map) = from.get(start..start + word.len()) else {
            continue;
        };
        if let Some(&at) = word_map.first()
            && !out.is_empty()
        {
            out.push(words.joiner);
            map.extend((usize::MIN..words.joiner.len_utf8()).map(|_byte| at));
        }
        out.push_str(word);
        map.extend_from_slice(word_map);
    }
}

fn push_sentence(current: &mut StrBuf, start: usize, found: &mut Vec<(usize, Str)>) {
    if current.as_str().chars().any(char::is_alphabetic) {
        found.push((start, Str::from(current.as_str().trim())));
    }
    current.clear();
}

fn split_paragraph(paragraph: &Paragraph, found: &mut Vec<(usize, Str)>, words: &WordConfig) {
    let mut current = StrBuf::with_capacity(paragraph.text.len());
    let mut start = usize::MIN;
    let mut chars = paragraph.text.char_indices().peekable();
    while let Some((at, ch)) = chars.next() {
        if let Some(&from) = paragraph.from.get(at)
            && current.is_empty()
        {
            start = from;
        }
        current.push(ch);
        if words.sentence_ends.contains(ch)
            && chars.peek().is_none_or(|&(_at, next)| next.is_whitespace())
        {
            push_sentence(&mut current, start, found);
            let _: Option<(usize, char)> = chars.next_if(|&(_at, next)| next.is_whitespace());
        }
    }
    push_sentence(&mut current, start, found);
}
