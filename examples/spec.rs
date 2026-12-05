#[path = "../tests/agreement/mod.rs"]
pub mod agreement;

use std::collections::BTreeMap;
use std::fs;
use std::process::ExitCode;

use jargonlint::Str;

use crate::agreement::{
    Fixture, Snapshot, Word, fluent_spans, kind, language, lint, proven, snapshot, snapshot_path,
    sources, span_words, word_kinds,
};

const FLUENT: &str = "fluent";
const FLUENT_ORACLE: &str = "fluent-syntax";
const OWN: &str = "jargonlint";
const SKIP: &str = "skip";
const SYNTAX: &str = "tests/fixtures/syntax";

fn main() -> ExitCode {
    match run() {
        Some(()) => ExitCode::SUCCESS,
        None => ExitCode::FAILURE,
    }
}

fn run() -> Option<()> {
    let lint = lint()?;
    let ours = &lint;
    let mut paths = fs::read_dir(SYNTAX)
        .ok()?
        .map(|entry| entry.ok().map(|found| found.path()))
        .collect::<Option<Vec<_>>>()?;
    paths.sort();
    let mut snapshots: BTreeMap<Str, Snapshot> = BTreeMap::new();
    for path in paths {
        let name = path.to_str()?;
        let file = path.file_name()?.to_str()?;
        let text = Str::from_utf8(fs::read(&path).ok()?).ok()?;
        let language = language(ours, name, &text)?;
        let sources = sources(language)?;
        let spans = sources.as_ref().map(|found| found.spans());
        let over = spans.as_ref().and_then(|found| found.get(file).copied());
        let mine = word_kinds(ours, name, &text)?;
        let before = snapshot(language);
        let kept = before
            .as_ref()
            .and_then(|found| found.fixture.iter().find(|each| each.path.as_ref() == file))
            .and_then(Fixture::decode)
            .filter(|words| {
                words
                    .iter()
                    .map(|&(_line, word, _kind)| word)
                    .eq(mine.iter().map(|&(_line, word, _kind)| word))
            });
        let theirs: Vec<Word<'_>> = match kept {
            Some(words) => words
                .iter()
                .zip(&mine)
                .map(|(&(_line, _word, found), &(line, word, _own))| (line, word, found))
                .collect(),
            None if language == FLUENT => span_words(ours, &text, &fluent_spans(&text)),
            None => word_kinds(ours, name, &text)?,
        };
        let proven = proven(language)?;
        let words = theirs
            .into_iter()
            .zip(&mine)
            .map(|((line, word, found), &(_line, _word, own))| {
                let at = Str::offset(&text, word);
                let source = over.and_then(|list| {
                    list.iter()
                        .rev()
                        .find(|&(start, end, _kind)| *start <= at && at < *end)
                });
                let spec = match source.map(|(_start, _end, named)| named.as_ref()) {
                    Some(SKIP) | None => {
                        if proven.contains(&(Str::lowercase(word), own, found)) {
                            own
                        } else {
                            found
                        }
                    }
                    Some(named) => kind(named)?,
                };
                Some((line, word, spec))
            })
            .collect::<Option<Vec<_>>>()?;
        let named = match (&sources, &before, language == FLUENT) {
            (Some(found), _, _) => Str::from(found.oracle.as_ref()),
            (None, Some(found), _) => Str::from(found.oracle.as_ref()),
            (None, None, true) => Str::from(FLUENT_ORACLE),
            (None, None, false) => Str::from(OWN),
        };
        snapshots
            .entry(Str::from(language))
            .or_insert_with(|| Snapshot {
                fixture: Vec::new(),
                oracle: Box::from(named.as_ref()),
            })
            .fixture
            .push(Fixture::encode(file, &words));
    }
    fs::create_dir_all("tests/fixtures/spec").ok()?;
    for (language, snapshot) in snapshots {
        fs::write(
            snapshot_path(&language).as_ref(),
            toml::to_string_pretty(&snapshot).ok()?,
        )
        .ok()?;
    }
    Some(())
}
