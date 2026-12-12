use core::iter;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::env;
use std::ffi::OsStr;
use std::fs::{File, create_dir_all, read, read_dir};
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};

const BASE: &str = include_str!("assets/12dicts/words.txt");
const CMUDICT: &str = include_str!("assets/cmudict/cmudict.dict");
const CODE: &str = include_str!("assets/cspell/code.txt");
const COMMON: &str = "w";
const CSPELL: &str = include_str!("assets/cspell/words.txt");
const ES_ENDS: [&str; 5] = ["s", "x", "z", "ch", "sh"];
const FILES: &str = "[rules.syntax.files]\n";
const FOLDER: &str = "assets/defaults.toml.d";
const FORMS: &str = include_str!("assets/12dicts/forms.txt");
const KNOWN: &str = include_str!("assets/12dicts/known.txt");
const MAIN: &str = "assets/defaults.toml";
const NAME: &str = "n";
const NONE: &str = "-";
const NOTICE: &str = include_str!("assets/wordnet/notice.txt");
const PARSER: &str = "[rules.syntax.parsers.";
const SKIP_ENDS: [&str; 3] = ["ed", "ing", "s"];
const TABLE: &str = "[rules.syntax.parsers]\n";
const WORDNET_FORMS: &str = include_str!("assets/wordnet/forms.txt");
const WORDNET_SETS: &str = include_str!("assets/wordnet/sets.txt");

type Forms = (Box<str>, (char, char), Vec<Box<str>>);

#[derive(Default)]
struct Word {
    base: Option<Box<str>>,
    common: bool,
    senses: BTreeMap<(Box<str>, usize), usize>,
}

type Words = BTreeMap<Box<str>, Word>;

fn add_forms(words: &mut Words) -> io::Result<()> {
    let mut forms = Vec::with_capacity(WORDNET_FORMS.lines().count());
    for line in WORDNET_FORMS.lines() {
        let (form, base) = line.split_once(' ').ok_or_else(|| io::Error::other(line))?;
        forms.push((Box::from(form), Box::from(base)));
    }
    for (base, _head, parts) in word_forms() {
        forms.extend(
            parts
                .into_iter()
                .map(|form| (form, Box::from(base.as_ref()))),
        );
    }
    for (form, base) in forms {
        if form != base && words.get(&base).is_some_and(|word| word.common) {
            let word = words.entry(form).or_default();
            if !word.common {
                word.senses.clear();
            }
            word.base = word.base.take().or(Some(base));
        }
    }
    Ok(())
}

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
    for (base, head, forms) in word_forms() {
        for (word, tag) in
            iter::once((base, head.0)).chain(forms.into_iter().map(|form| (form, head.1)))
        {
            if known.contains(&word) {
                let _new = tags.entry(word).or_default().insert(tag);
            }
        }
    }
    let cspell: BTreeSet<Box<str>> = CSPELL.lines().filter_map(lowercase).collect();
    for word in cspell
        .iter()
        .filter(|word| !SKIP_ENDS.iter().any(|end| word.ends_with(end)))
    {
        let end = if ES_ENDS.iter().any(|end| word.ends_with(end)) {
            "es"
        } else {
            "s"
        };
        let plural: Box<str> = word.chars().chain(end.chars()).collect();
        if cspell.contains(&plural) && !tags.contains_key(word) && !tags.contains_key(&plural) {
            let _new = tags.entry(plural).or_default().insert('p');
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
    println!("cargo::rerun-if-changed=assets/cspell/code.txt");
    println!("cargo::rerun-if-changed=assets/cspell/words.txt");
    println!("cargo::rerun-if-changed=assets/defaults.toml");
    println!("cargo::rerun-if-changed=assets/defaults.toml.d");
    println!("cargo::rerun-if-changed=assets/wordnet/forms.txt");
    println!("cargo::rerun-if-changed=assets/wordnet/notice.txt");
    println!("cargo::rerun-if-changed=assets/wordnet/sets.txt");
    println!("cargo::rerun-if-changed=build.rs");
    let out = env::var_os("OUT_DIR").ok_or_else(|| io::Error::other("OUT_DIR is not set"))?;
    let base: BTreeSet<&str> = BASE
        .split_inclusive('\n')
        .chain(CSPELL.split_inclusive('\n'))
        .chain(CODE.split_inclusive('\n'))
        .collect();
    write_lines(
        &PathBuf::from(&out).join("base.txt"),
        &base.into_iter().collect::<Vec<_>>(),
    )?;
    split_parsers(&PathBuf::from(&out))?;
    write_pos(&PathBuf::from(&out))?;
    write_tree(&PathBuf::from(&out))?;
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
    let _order = write_map(&mut file, &entries)?;
    file.flush()
}

fn read_sets(out: &Path) -> io::Result<(Words, Vec<usize>)> {
    let mut words = Words::new();
    let mut sets = BufWriter::new(File::create(out.join("sets.txt"))?);
    let mut set_lines = Vec::with_capacity(WORDNET_SETS.lines().count());
    for (set, line) in WORDNET_SETS.lines().enumerate() {
        let mut fields = line.split(' ');
        let (Some(pos), Some(list), Some(broader), Some(one_of)) =
            (fields.next(), fields.next(), fields.next(), fields.next())
        else {
            return Err(io::Error::other(line));
        };
        let mut row = Vec::with_capacity(line.len());
        let items: Vec<&str> = list.split(',').filter(|item| *item != NONE).collect();
        write!(row, "{pos} {}", items.len())?;
        for item in items {
            let (name, number) = item
                .split_once('.')
                .and_then(|(name, number)| Some((name, number.parse::<usize>().ok()?)))
                .ok_or_else(|| io::Error::other(item))?;
            let key = lowercase(name).ok_or_else(|| io::Error::other(item))?;
            write!(row, " {key} {number}")?;
            let word = words.entry(key).or_default();
            word.common |= one_of == NONE && name.starts_with(|ch: char| ch.is_ascii_lowercase());
            let sense = word.senses.entry((pos.into(), set)).or_insert(number);
            *sense = (*sense).min(number);
        }
        for id in broader.split(',').filter(|id| *id != NONE) {
            write!(row, " {id}")?;
        }
        writeln!(row)?;
        sets.write_all(&row)?;
        set_lines.push(row.len());
    }
    sets.flush()?;
    Ok((words, set_lines))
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
    let mut paths = read_dir(FOLDER)?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<io::Result<Vec<_>>>()?;
    paths.sort();
    let mut files_bytes = Vec::with_capacity(paths.len());
    for path in &paths {
        if path.extension() != Path::new(MAIN).extension() {
            return Err(io::Error::other(path.to_string_lossy()));
        }
        files_bytes.push(read(path)?);
    }
    let texts = files_bytes
        .iter()
        .map(|bytes| str::from_utf8(bytes).map_err(io::Error::other))
        .collect::<io::Result<Vec<_>>>()?;
    let main = read(MAIN)?;
    let mut defaults = vec![str::from_utf8(&main).map_err(io::Error::other)?];
    let mut files = vec![FILES];
    let mut parsers: Vec<(&str, Vec<&str>)> = Vec::with_capacity(paths.len());
    for (path, &text) in paths.iter().zip(&texts) {
        let (mut inside, mut in_files) = (false, false);
        for line in text.split_inclusive('\n') {
            if line.starts_with('[') {
                let name = line
                    .trim_end()
                    .strip_prefix(PARSER)
                    .and_then(|rest| rest.strip_suffix(']'));
                (inside, in_files) = (name.is_some(), line.trim_end() == FILES.trim_end());
                if let Some(name) = name {
                    let name = name.trim_matches('"');
                    if path.file_stem().and_then(OsStr::to_str) != Some(name)
                        || !name
                            .chars()
                            .all(|ch| ch.is_ascii_alphanumeric() || ch == '-')
                    {
                        return Err(io::Error::other(line));
                    }
                    parsers.push((name, Vec::with_capacity(usize::MIN)));
                }
                if inside || in_files {
                    continue;
                }
            }
            match parsers.last_mut() {
                Some((_name, body)) if inside => body.push(line),
                _ if in_files => files.push(line),
                _ => defaults.push(line),
            }
        }
    }
    defaults.extend(files);
    defaults.push(TABLE);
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

fn word_forms() -> Vec<Forms> {
    let mut found = Vec::with_capacity(FORMS.lines().count());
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
        let Some(base) = lowercase(base) else {
            continue;
        };
        let mut parts = Vec::with_capacity(usize::MIN);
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
            parts.extend(lowercase(part.trim()));
        }
        found.push((base, head, parts));
    }
    found
}

fn write_ends(file: &mut impl Write, lines: impl Iterator<Item = usize>) -> io::Result<()> {
    writeln!(file, "&[")?;
    let mut end = usize::MIN;
    for len in lines {
        end += len;
        separated(file, end.try_into().map_err(io::Error::other)?)?;
        writeln!(file, ",")?;
    }
    write!(file, "]")
}

fn write_lines(path: &Path, lines: &[&str]) -> io::Result<()> {
    let mut file = BufWriter::new(File::create(path)?);
    for line in lines {
        file.write_all(line.as_bytes())?;
    }
    file.flush()
}

fn write_map(file: &mut impl Write, entries: &[(&str, u8)]) -> io::Result<Vec<usize>> {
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
    write!(file, "\")")?;
    Ok(state.map)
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
    write!(file, "PartsOfSpeech {{ dictionary: ")?;
    let _order = write_map(&mut file, &entries)?;
    writeln!(file, ", labels: &[")?;
    for label in &labels {
        writeln!(file, "\"{label}\",")?;
    }
    writeln!(file, "] }}")?;
    file.flush()
}

fn write_tree(out: &Path) -> io::Result<()> {
    let (mut words, set_lines) = read_sets(out)?;
    add_forms(&mut words)?;
    let mut lines = Vec::with_capacity(words.len());
    let mut keys = Vec::with_capacity(words.len());
    for (key, word) in &words {
        let mut line = Vec::with_capacity(usize::MIN);
        let class = match (word.senses.is_empty(), word.common) {
            (true, _) => NONE,
            (false, true) => COMMON,
            (false, false) => NAME,
        };
        match &word.base {
            Some(base) => write!(line, "{base} {class}")?,
            None => write!(line, "{NONE} {class}")?,
        }
        let mut senses: Vec<(&(Box<str>, usize), &usize)> = word.senses.iter().collect();
        senses.sort_by(|left, right| {
            (&left.0.0, left.1, left.0.1).cmp(&(&right.0.0, right.1, right.0.1))
        });
        for (&(_, set), number) in senses {
            write!(line, " {set} {number}")?;
        }
        writeln!(line)?;
        keys.push((key.as_ref(), u8::MIN));
        lines.push(line);
    }
    let mut file = BufWriter::new(File::create(out.join("wordnet.rs"))?);
    write!(file, "WordTree {{ words: ")?;
    let order = write_map(&mut file, &keys)?;
    let mut text = BufWriter::new(File::create(out.join("words.txt"))?);
    let mut ordered = Vec::with_capacity(order.len());
    for index in order {
        let line = lines.get(index).ok_or_else(|| io::Error::other("index"))?;
        text.write_all(line)?;
        ordered.push(line.len());
    }
    text.flush()?;
    writeln!(
        file,
        ", entries: include_str!(concat!(env!(\"OUT_DIR\"), \"/words.txt\")), entry_ends: "
    )?;
    write_ends(&mut file, ordered.into_iter())?;
    writeln!(
        file,
        ", sets: include_str!(concat!(env!(\"OUT_DIR\"), \"/sets.txt\")), set_ends: "
    )?;
    write_ends(&mut file, set_lines.into_iter())?;
    writeln!(file, ", none: \"{NONE}\", name: \"{NAME}\" }}")?;
    file.flush()
}
