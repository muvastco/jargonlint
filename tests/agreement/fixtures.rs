use std::fs;
use std::path::PathBuf;

use jargonlint::Str;

const SYNTAX: &str = "tests/fixtures/syntax";

pub fn fixtures() -> Option<Vec<(Str, PathBuf)>> {
    let mut found = Vec::with_capacity(usize::MIN);
    for folder in fs::read_dir(SYNTAX).ok()? {
        let folder = folder.ok()?;
        let parser = folder.file_name();
        for entry in fs::read_dir(folder.path()).ok()? {
            found.push((Str::from(parser.to_str()?), entry.ok()?.path()));
        }
    }
    found.sort();
    Some(found)
}
