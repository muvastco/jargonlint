use std::fs;
use std::path::{Path, PathBuf};

use googletest::prelude::*;

pub(crate) fn rust_files(dir: &Path, files: &mut Vec<PathBuf>) -> Result<()> {
    for entry in fs::read_dir(dir).or_fail()? {
        let path = entry.or_fail()?.path();
        if path.is_dir() {
            rust_files(&path, files)?;
        }
        if path.extension().is_some_and(|ext| ext == "rs") {
            files.push(path);
        }
    }
    Ok(())
}
