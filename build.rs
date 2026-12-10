use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::env;
use std::fs::{File, create_dir_all};
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};

const CMUDICT: &str = include_str!("assets/cmudict/cmudict.dict");
const DEFAULTS: &str = include_str!("assets/defaults.toml");
const FORMS: &str = include_str!("assets/12dicts/forms.txt");
const KNOWN: &str = include_str!("assets/12dicts/known.txt");
const NOTICE: &str = include_str!("assets/wordnet/notice.txt");
const PARSER: &str = "[rules.syntax.parsers.";
const TABLE: &str = "[rules.syntax.parsers]\n\n";

fn entry(line: &str) -> Option<(&str, usize)> {
    let mut tokens = line.split_whitespace().take_while(|token| *token != "#");
    let word = tokens.next().filter(|word| !word.contains('('))?;
    let count = tokens
        .filter(|phone| phone.ends_with(|ch: char| ch.is_ascii_digit()))
        .count();
    Some((word, count))
}

fn letters() -> BTreeMap<Box<str>, BTreeSet<char>> {
    let known: HashSet<Box<str>> = KNOWN
        .lines()
        .filter_map(|line| lowercase(line.trim().trim_end_matches(['%', '!'])))
        .collect();
    let mut tags: BTreeMap<Box<str>, BTreeSet<char>> = BTreeMap::new();
    let mut add = |word: Option<Box<str>>, tag: char| {
        if let Some(word) = word.filter(|word| known.contains(word)) {
            let _new = tags.entry(word).or_default().insert(tag);
        }
    };
    for line in FORMS.lines() {
        let Some((base, rest)) = line.split_once(' ') else {
            continue;
        };
        let Some((head, form)) = rest
            .strip_prefix('N')
            .map(|rest| (('n', 'p'), rest))
            .or_else(|| rest.strip_prefix('V').map(|rest| (('v', 'v'), rest)))
            .or_else(|| rest.strip_prefix('A').map(|rest| (('a', 'a'), rest)))
        else {
            continue;
        };
        let Some(forms) = form.strip_prefix(": ").filter(|_forms| !base.is_empty()) else {
            continue;
        };
        add(lowercase(base), head.0);
        for part in forms.split(['|', ',']) {
            let Some(part) = part.trim().split(' ').next() else {
                continue;
            };
            if part.is_empty() || part.ends_with(['!', '?']) {
                continue;
            }
            let part: Box<str> = part
                .chars()
                .filter(|ch| !matches!(ch, '~' | '<' | '{' | '}') && !ch.is_ascii_digit())
                .collect();
            add(lowercase(part.trim()), head.1);
        }
    }
    tags
}

fn lowercase(word: &str) -> Option<Box<str>> {
    let word: Box<str> = word.chars().map(|ch| ch.to_ascii_lowercase()).collect();
    (!word.is_empty() && word.bytes().all(|byte| byte.is_ascii_lowercase())).then_some(word)
}

fn main() -> io::Result<()> {
    println!("cargo::rerun-if-changed=assets/12dicts/forms.txt");
    println!("cargo::rerun-if-changed=assets/12dicts/known.txt");
    println!("cargo::rerun-if-changed=assets/cmudict/cmudict.dict");
    println!("cargo::rerun-if-changed=assets/defaults.toml");
    println!("cargo::rerun-if-changed=assets/wordnet/notice.txt");
    println!("cargo::rerun-if-changed=build.rs");
    let out = env::var_os("OUT_DIR").ok_or_else(|| io::Error::other("OUT_DIR is not set"))?;
    split_parsers(&PathBuf::from(&out))?;
    write_pos(&PathBuf::from(&out))?;
    let version = env::var("CARGO_PKG_VERSION").map_err(io::Error::other)?;
    let mut version_file = File::create(PathBuf::from(&out).join("version.txt"))?;
    writeln!(version_file, "{version}")?;
    version_file.write_all(NOTICE.as_bytes())?;
    let mut file = BufWriter::new(File::create(PathBuf::from(out).join("cmudict.rs"))?);
    let lines = CMUDICT.lines().count();
    let mut seen = HashSet::with_capacity(lines);
    let mut entries = Vec::with_capacity(lines);
    for (word, count) in CMUDICT.lines().filter_map(entry) {
        if word.contains(['"', '\\']) {
            return Err(io::Error::other(word));
        }
        if seen.insert(word) {
            entries.push((word, u8::try_from(count).map_err(io::Error::other)?));
        }
    }
    write_map(&mut file, &entries)?;
    file.flush()
}

fn separated(file: &mut impl Write, number: u64) -> io::Result<()> {
    if number < 0x1_0000 {
        write!(file, "0x{number:X}")
    } else {
        separated(file, number >> 16_u32)?;
        write!(file, "_{:04X}", number & 0xFFFF)
    }
}

fn split_parsers(out: &Path) -> io::Result<()> {
    let mut defaults = Vec::with_capacity(DEFAULTS.lines().count());
    let mut parsers: Vec<(&str, Vec<&str>)> = Vec::with_capacity(
        DEFAULTS
            .lines()
            .filter(|line| line.starts_with(PARSER))
            .count(),
    );
    let mut inside = false;
    for line in DEFAULTS.split_inclusive('\n') {
        if line.starts_with('[') {
            let name = line
                .trim_end()
                .strip_prefix(PARSER)
                .and_then(|rest| rest.strip_suffix(']'));
            inside = name.is_some();
            if let Some(name) = name {
                if parsers.is_empty() {
                    defaults.push(TABLE);
                }
                let name = name.trim_matches('"');
                if !name
                    .chars()
                    .all(|ch| ch.is_ascii_alphanumeric() || ch == '-')
                {
                    return Err(io::Error::other(line));
                }
                parsers.push((name, Vec::with_capacity(usize::MIN)));
                continue;
            }
        }
        match parsers.last_mut() {
            Some((_name, text)) if inside => text.push(line),
            _ => defaults.push(line),
        }
    }
    write_lines(&out.join("defaults.toml"), &defaults)?;
    create_dir_all(out.join("parsers"))?;
    let mut file = BufWriter::new(File::create(out.join("parsers.rs"))?);
    writeln!(file, "&[")?;
    for (name, text) in &parsers {
        write_lines(&out.join("parsers").join(name), text)?;
        writeln!(
            file,
            "(\"{name}\", include_str!(concat!(env!(\"OUT_DIR\"), \"/parsers/{name}\"))),"
        )?;
    }
    writeln!(file, "]")?;
    file.flush()
}

fn write_lines(path: &Path, lines: &[&str]) -> io::Result<()> {
    let mut file = BufWriter::new(File::create(path)?);
    for line in lines {
        file.write_all(line.as_bytes())?;
    }
    file.flush()
}

fn write_map(file: &mut impl Write, entries: &[(&str, u8)]) -> io::Result<()> {
    let words: Vec<&str> = entries.iter().map(|&(word, _)| word).collect();
    let state = phf_generator::generate_hash(&words);
    write!(file, "Dictionary::new(")?;
    separated(file, state.key)?;
    writeln!(file, ", &[")?;
    for &(first, second) in &state.disps {
        write!(file, "(")?;
        separated(file, first.into())?;
        write!(file, ", ")?;
        separated(file, second.into())?;
        writeln!(file, "),")?;
    }
    writeln!(file, "], &[")?;
    let mut start = usize::MIN;
    for &index in &state.map {
        let &(word, count) = entries
            .get(index)
            .ok_or_else(|| io::Error::other("index"))?;
        write!(file, "(")?;
        separated(file, start.try_into().map_err(io::Error::other)?)?;
        writeln!(
            file,
            ", {}, {count}),",
            u8::try_from(word.len()).map_err(io::Error::other)?
        )?;
        start += word.len();
    }
    write!(file, "], \"")?;
    for &index in &state.map {
        if let Some(&(word, _)) = entries.get(index) {
            write!(file, "{word}")?;
        }
    }
    write!(file, "\")")
}

fn write_pos(out: &Path) -> io::Result<()> {
    let table: Vec<(Box<str>, Box<str>)> = letters()
        .into_iter()
        .map(|(word, tags)| (word, tags.into_iter().collect()))
        .collect();
    let mut labels: Vec<&str> = Vec::with_capacity(usize::MIN);
    let mut entries = Vec::with_capacity(table.len());
    for (word, tags) in &table {
        if !labels.contains(&tags.as_ref()) {
            labels.push(tags.as_ref());
        }
        let index = labels
            .iter()
            .position(|label| *label == tags.as_ref())
            .ok_or_else(|| io::Error::other(word.as_ref()))?;
        entries.push((
            word.as_ref(),
            u8::try_from(index).map_err(io::Error::other)?,
        ));
    }
    let mut file = BufWriter::new(File::create(out.join("pos.rs"))?);
    write!(file, "PartsOfSpeech::new(")?;
    write_map(&mut file, &entries)?;
    writeln!(file, ", &[")?;
    for label in &labels {
        writeln!(file, "\"{label}\",")?;
    }
    writeln!(file, "])")?;
    file.flush()
}
