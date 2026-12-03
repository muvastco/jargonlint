use std::collections::HashSet;
use std::env;
use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::PathBuf;

const CMUDICT: &str = include_str!("assets/cmudict/cmudict.dict");

fn entry(line: &str) -> Option<(&str, usize)> {
    let mut tokens = line.split_whitespace().take_while(|token| *token != "#");
    let word = tokens.next().filter(|word| !word.contains('('))?;
    let count = tokens
        .filter(|phone| phone.ends_with(|ch: char| ch.is_ascii_digit()))
        .count();
    Some((word, count))
}

fn main() -> io::Result<()> {
    println!("cargo::rerun-if-changed=assets/cmudict/cmudict.dict");
    println!("cargo::rerun-if-changed=build.rs");
    let out = env::var_os("OUT_DIR").ok_or_else(|| io::Error::other("OUT_DIR is not set"))?;
    let mut file = BufWriter::new(File::create(PathBuf::from(out).join("cmudict.rs"))?);
    let mut seen = HashSet::new();
    let mut entries = Vec::new();
    for (word, count) in CMUDICT.lines().filter_map(entry) {
        if word.contains(['"', '\\']) {
            return Err(io::Error::other(word));
        }
        if seen.insert(word) {
            entries.push((word, u8::try_from(count).map_err(io::Error::other)?));
        }
    }
    let words: Vec<&str> = entries.iter().map(|&(word, _)| word).collect();
    let state = phf_generator::generate_hash(&words);
    write!(file, "Dictionary::new(")?;
    separated(&mut file, state.key)?;
    writeln!(file, ", &[")?;
    for &(first, second) in &state.disps {
        write!(file, "(")?;
        separated(&mut file, first.into())?;
        write!(file, ", ")?;
        separated(&mut file, second.into())?;
        writeln!(file, "),")?;
    }
    writeln!(file, "], &[")?;
    for &index in &state.map {
        let &(word, count) = entries
            .get(index)
            .ok_or_else(|| io::Error::other("index"))?;
        writeln!(file, "(\"{word}\", {count}),")?;
    }
    writeln!(file, "])")?;
    file.flush()
}

fn separated(file: &mut impl Write, number: u64) -> io::Result<()> {
    if number < 1000 {
        write!(file, "{number}")
    } else {
        separated(file, number.div_euclid(1000))?;
        write!(file, "_{:03}", number.rem_euclid(1000))
    }
}
