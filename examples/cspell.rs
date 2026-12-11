use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::path::Path;
use std::process::ExitCode;

use jargonlint::{Str, StrBuf};

const BASE: &str = "assets/12dicts/words.txt";
const ES_ENDS: [&str; 5] = ["s", "x", "z", "ch", "sh"];
const LIST: &str = "dict";
const MIN_LETTERS: usize = 2;
const OUT: &str = "assets/cspell/words.txt";
const VOWELS: [char; 5] = ['a', 'e', 'i', 'o', 'u'];

fn add(words: &mut BTreeSet<Str>, word: &str) {
    if word.chars().filter(char::is_ascii_lowercase).count() < MIN_LETTERS {
        return;
    }
    if let Some(stem) = word.strip_suffix('y')
        && !stem.ends_with(VOWELS)
    {
        insert(words, stem, "ies");
        insert(words, stem, "ied");
        insert(words, word, "ing");
    } else if let Some(stem) = word.strip_suffix('e') {
        insert(words, word, "s");
        insert(words, word, "d");
        insert(words, stem, "ing");
    } else {
        let es = ES_ENDS.iter().any(|end| word.ends_with(end));
        insert(words, word, if es { "es" } else { "s" });
        insert(words, word, "ed");
        insert(words, word, "ing");
    }
    insert(words, word, "");
}

fn entry(words: &mut BTreeSet<Str>, line: &str) {
    let line = line.trim().trim_matches(|ch| ch == '*' || ch == '+');
    if line.is_empty() || line.starts_with('#') || line.chars().any(|ch| ch.is_ascii_digit()) {
        return;
    }
    for chunk in line.split(|ch: char| !ch.is_ascii_alphabetic() && ch != '\'') {
        add(words, &Str::lowercase(chunk));
        let mut part = StrBuf::new();
        let mut last_lower = false;
        for ch in chunk.chars() {
            if ch.is_ascii_uppercase() && last_lower {
                add(words, &Str::lowercase(&part.take()));
            }
            last_lower = ch.is_ascii_lowercase();
            part.push(ch);
        }
        add(words, &Str::lowercase(&part.take()));
    }
}

fn insert(words: &mut BTreeSet<Str>, stem: &str, end: &str) {
    let mut form = StrBuf::new();
    form.push_str(stem);
    form.push_str(end);
    let _new = words.insert(form.take());
}

fn main() -> ExitCode {
    match env::args().nth(1).and_then(|dir| run(Path::new(&dir))) {
        Some(()) => ExitCode::SUCCESS,
        None => ExitCode::FAILURE,
    }
}

fn read(path: &Path) -> Option<Str> {
    Str::from_utf8(fs::read(path).ok()?).ok()
}

fn run(dir: &Path) -> Option<()> {
    let base = read(Path::new(BASE))?;
    let base: BTreeSet<&str> = base.lines().collect();
    let mut words = BTreeSet::new();
    for package in fs::read_dir(dir).ok()? {
        for file in fs::read_dir(package.ok()?.path().join(LIST)).ok()? {
            let path = file.ok()?.path();
            if path.extension().is_some_and(|end| end == "txt") {
                for line in read(&path)?.lines() {
                    entry(&mut words, line);
                }
            }
        }
    }
    let mut out = StrBuf::new();
    for word in words.iter().filter(|word| !base.contains(word.as_ref())) {
        out.push_str(word);
        out.push('\n');
    }
    fs::write(OUT, out.as_str()).ok()
}
