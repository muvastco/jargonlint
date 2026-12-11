use core::iter;
use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use jargonlint::{Str, StrBuf};

const BASE: &str = "assets/12dicts/words.txt";
const CODE: &str = "assets/cspell/code.txt";
const ES_ENDS: [&str; 5] = ["s", "x", "z", "ch", "sh"];
const FORMS: &str = "assets/12dicts/forms.txt";
const KNOWN: &str = "assets/12dicts/known.txt";
const LIST: &str = "dict";
const MIN_LETTERS: usize = 2;
const MIN_PACKAGES: usize = 2;
const OUT: &str = "assets/cspell/words.txt";
const SOFTWARE: [&str; 2] = ["dict-fullstack", "dict-software-terms"];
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

fn code(dirs: &[&Path], have: &BTreeSet<Str>) -> Option<Str> {
    let known: BTreeSet<Str> = read(Path::new(KNOWN))?
        .lines()
        .map(|line| Str::lowercase(line.trim_end_matches(['%', '!'])))
        .filter(|word| !word.is_empty() && word.bytes().all(|byte| byte.is_ascii_lowercase()))
        .collect();
    let mut heads = BTreeMap::new();
    let mut forms: BTreeMap<Str, BTreeSet<Str>> = BTreeMap::new();
    for line in read(Path::new(FORMS))?.lines() {
        let Some((base, rest)) = line.split_once(' ') else {
            continue;
        };
        let Some(list) = rest.get(1..).and_then(|rest| rest.strip_prefix(": ")) else {
            continue;
        };
        for part in list.split(['|', ',']) {
            let Some(word) = part.trim().split(' ').next() else {
                continue;
            };
            if word.is_empty() || word.ends_with(['!', '?']) {
                continue;
            }
            let mut letters = StrBuf::new();
            word.chars()
                .filter(char::is_ascii_alphabetic)
                .for_each(|ch| letters.push(ch));
            let form = Str::lowercase(&letters.take());
            let _head = heads
                .entry(Str::from(form.as_ref()))
                .or_insert_with(|| Str::from(base));
            let _new_form = forms.entry(Str::from(base)).or_default().insert(form);
        }
    }
    let mut packages: BTreeMap<Str, BTreeSet<usize>> = BTreeMap::new();
    for (index, dir) in dirs.iter().enumerate() {
        let mut words = BTreeSet::new();
        for path in lists(dir)? {
            for line in read(&path)?.lines() {
                entry(
                    &mut |word| {
                        let _new = words.insert(Str::from(word));
                    },
                    line,
                );
            }
        }
        for word in words.iter().filter(|word| known.contains(*word)) {
            let head = heads.get(word).map_or(word, |head| head);
            let _new = packages
                .entry(Str::from(head.as_ref()))
                .or_default()
                .insert(index);
        }
    }
    let mut out = StrBuf::new();
    let words: BTreeSet<&Str> = packages
        .iter()
        .filter(|(_head, found)| found.len() >= MIN_PACKAGES)
        .flat_map(|(head, _found)| iter::once(head).chain(forms.get(head).into_iter().flatten()))
        .filter(|word| known.contains(*word) && !have.contains(*word))
        .collect();
    for word in words {
        out.push_str(word);
        out.push('\n');
    }
    Some(out.take())
}

fn entry(add: &mut impl FnMut(&str), line: &str) {
    let line = line.trim().trim_matches(|ch| ch == '*' || ch == '+');
    if line.is_empty() || line.starts_with('#') || line.chars().any(|ch| ch.is_ascii_digit()) {
        return;
    }
    for chunk in line.split(|ch: char| !ch.is_ascii_alphabetic() && ch != '\'') {
        add(&Str::lowercase(chunk));
        let mut part = StrBuf::new();
        let mut last_lower = false;
        for ch in chunk.chars() {
            if ch.is_ascii_uppercase() && last_lower {
                add(&Str::lowercase(&part.take()));
            }
            last_lower = ch.is_ascii_lowercase();
            part.push(ch);
        }
        add(&Str::lowercase(&part.take()));
    }
}

fn insert(words: &mut BTreeSet<Str>, stem: &str, end: &str) {
    let mut form = StrBuf::new();
    form.push_str(stem);
    form.push_str(end);
    let _new = words.insert(form.take());
}

fn lists(dir: &Path) -> Option<Vec<PathBuf>> {
    let mut paths = Vec::with_capacity(usize::MIN);
    for file in fs::read_dir(dir.join(LIST)).ok()? {
        let path = file.ok()?.path();
        if path.extension().is_some_and(|end| end == "txt") {
            paths.push(path);
        }
    }
    Some(paths)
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
    let mut languages = Vec::with_capacity(usize::MIN);
    let mut packages = Vec::with_capacity(usize::MIN);
    for package in fs::read_dir(dir).ok()? {
        packages.push(package.ok()?.path());
    }
    packages.sort();
    for package in &packages {
        let name = package.file_name()?.to_str()?;
        if !SOFTWARE.iter().any(|software| name.starts_with(software)) {
            languages.push(package.as_path());
            continue;
        }
        for path in lists(package)? {
            for line in read(&path)?.lines() {
                entry(&mut |word| add(&mut words, word), line);
            }
        }
    }
    words.retain(|word| !base.contains(word.as_ref()));
    let mut out = StrBuf::new();
    for word in &words {
        out.push_str(word);
        out.push('\n');
    }
    fs::write(OUT, out.as_str()).ok()?;
    let have: BTreeSet<Str> = base
        .iter()
        .map(|word| Str::from(*word))
        .chain(words)
        .collect();
    fs::write(CODE, code(&languages, &have)?.as_ref()).ok()
}
