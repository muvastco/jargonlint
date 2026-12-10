use core::fmt::{Display, Write as _};
use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::Path;
use std::process::ExitCode;

use jargonlint::{Str, StrBuf};

const BROADER: &str = "@";
const DOMAIN: &str = ";c";
const FORMS_OUT: &str = "forms.txt";
const FORM_FILES: [&str; 4] = ["noun.exc", "verb.exc", "adj.exc", "adv.exc"];
const HEX: u32 = 16;
const NONE: &str = "-";
const NUMBER_FILE: &str = "index.sense";
const ONE_OF: &str = "@i";
const OUT: &str = "assets/wordnet";
const SETS_OUT: &str = "sets.txt";
const SET_FILES: [&str; 4] = ["data.noun", "data.verb", "data.adj", "data.adv"];

type Key<'text> = (&'text str, char);

fn forms(dir: &Path) -> Option<()> {
    let mut out = StrBuf::new();
    for file in FORM_FILES {
        for line in read(&dir.join(file))?.lines() {
            let (form, base) = line.split_once(' ')?;
            if is_word(form) && is_word(base) {
                writeln!(out, "{form} {base}").ok()?;
            }
        }
    }
    fs::write(Path::new(OUT).join(FORMS_OUT), out.as_str()).ok()
}

fn is_word(word: &str) -> bool {
    !word.is_empty() && word.bytes().all(|byte| byte.is_ascii_alphabetic())
}

fn key<'text>(offset: &'text str, pos: &str) -> Option<Key<'text>> {
    let pos = pos.chars().next()?;
    Some((offset, if pos == 's' { 'a' } else { pos }))
}

fn list<T>(out: &mut StrBuf, items: &[T]) -> Option<()>
where
    T: Display,
{
    out.push(' ');
    if items.is_empty() {
        out.push_str(NONE);
    }
    for (index, item) in items.iter().enumerate() {
        if index > usize::MIN {
            out.push(',');
        }
        write!(out, "{item}").ok()?;
    }
    Some(())
}

fn main() -> ExitCode {
    match env::args().nth(1).and_then(|dir| run(Path::new(&dir))) {
        Some(()) => ExitCode::SUCCESS,
        None => ExitCode::FAILURE,
    }
}

fn numbers(text: &str) -> Option<HashMap<(Str, Key<'_>), &str>> {
    let mut numbers = HashMap::with_capacity(text.lines().count());
    for line in text.lines() {
        let mut fields = line.split(' ');
        let (name, offset, number) = (fields.next()?, fields.next()?, fields.next()?);
        let (word, rest) = name.split_once('%')?;
        let pos = match rest.get(..1)? {
            "1" => "n",
            "2" => "v",
            "4" => "r",
            _ => "a",
        };
        let _old = numbers.insert((Str::lowercase(word), key(offset, pos)?), number);
    }
    Some(numbers)
}

fn read(path: &Path) -> Option<Str> {
    Str::from_utf8(fs::read(path).ok()?).ok()
}

fn row(
    out: &mut StrBuf,
    fields: &[&str],
    ids: &HashMap<Key<'_>, usize>,
    numbers: &HashMap<(Str, Key<'_>), &str>,
) -> Option<()> {
    let own = key(fields.first()?, fields.get(2)?)?;
    let count = fields
        .get(3)?
        .chars()
        .try_fold(usize::MIN, |count, digit| {
            count
                .checked_mul(usize::try_from(HEX).ok()?)?
                .checked_add(usize::try_from(digit.to_digit(HEX)?).ok()?)
        })?;
    out.push(own.1);
    out.push(' ');
    let mut any = false;
    for pair in fields.get(4..)?.chunks(2).take(count) {
        let word = pair.first()?.split('(').next()?;
        if !is_word(word) {
            continue;
        }
        let number = numbers.get(&(Str::lowercase(word), own))?;
        if any {
            out.push(',');
        }
        write!(out, "{word}.{number}").ok()?;
        any = true;
    }
    if !any {
        out.push_str(NONE);
    }
    let rest = fields.get(4..)?.get(count.checked_mul(2)?..)?;
    let links: usize = rest.first()?.parse().ok()?;
    let mut broader = Vec::with_capacity(links);
    let mut one_of = Vec::with_capacity(links);
    let mut topics = Vec::with_capacity(links);
    for link in rest.get(1..)?.chunks(4).take(links) {
        let target = *ids.get(&key(link.get(1)?, link.get(2)?)?)?;
        match *link.first()? {
            BROADER => broader.push(target),
            ONE_OF => one_of.push(target),
            DOMAIN => topics.push(target),
            _ => {}
        }
    }
    list(out, &broader)?;
    list(out, &one_of)?;
    list(out, &topics)?;
    out.push('\n');
    Some(())
}

fn run(dir: &Path) -> Option<()> {
    let number_text = read(&dir.join(NUMBER_FILE))?;
    let numbers = numbers(&number_text)?;
    let texts = SET_FILES
        .iter()
        .map(|file| read(&dir.join(file)))
        .collect::<Option<Vec<Str>>>()?;
    let rows = texts
        .iter()
        .flat_map(|text| text.lines())
        .filter(|line| !line.is_empty() && !line.starts_with(' '))
        .map(|line| Some(line.split(" | ").next()?.split(' ').collect()))
        .collect::<Option<Vec<Vec<&str>>>>()?;
    let mut ids = HashMap::with_capacity(rows.len());
    for (index, fields) in rows.iter().enumerate() {
        let _old = ids.insert(key(fields.first()?, fields.get(2)?)?, index);
    }
    let mut out = StrBuf::new();
    for fields in &rows {
        row(&mut out, fields, &ids, &numbers)?;
    }
    fs::write(Path::new(OUT).join(SETS_OUT), out.as_str()).ok()?;
    forms(dir)
}
