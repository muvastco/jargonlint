use serde::Deserialize;

use crate::model::FileConfig;
use crate::shared::Str;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct FilesSchema {
    common: Box<str>,
    binary_bytes: usize,
    byte_order_mark: char,
    check: Box<str>,
    config: Box<str>,
    end_glob: Box<str>,
    every: Vec<Box<str>>,
    git: Box<str>,
    glob_chars: Box<str>,
    grade: Box<str>,
    init_grade: Vec<Box<str>>,
    init_presets_skip: Vec<Box<str>>,
    init_skip: Vec<Box<str>>,
    init_symbols: Vec<Box<str>>,
    init_text: Vec<Box<str>>,
    init_words: Vec<Box<str>>,
    name: Box<str>,
    negate: char,
    path: Box<str>,
    paths: Vec<Box<str>>,
    presets: Box<str>,
    root: Box<str>,
    skip: Box<str>,
    skip_paths: Box<str>,
    stdin: Box<str>,
    stdout: Box<str>,
    stdout_bytes: usize,
    symbols: Box<str>,
    terms: Box<str>,
    text: Box<str>,
    type_words: Vec<(Box<str>, Box<str>)>,
    words: Box<str>,
}

impl FilesSchema {
    pub(crate) fn into_files(self) -> FileConfig {
        FileConfig {
            common: Str::from(self.common),
            binary_bytes: self.binary_bytes,
            byte_order_mark: self.byte_order_mark,
            check: Str::from(self.check),
            config: Str::from(self.config),
            end_glob: Str::from(self.end_glob),
            every: self.every.into_iter().map(Str::from).collect(),
            git: Str::from(self.git),
            glob_chars: Str::from(self.glob_chars),
            grade: Str::from(self.grade),
            init_grade: self.init_grade.into_iter().map(Str::from).collect(),
            init_presets_skip: self.init_presets_skip.into_iter().map(Str::from).collect(),
            init_skip: self.init_skip.into_iter().map(Str::from).collect(),
            init_symbols: self.init_symbols.into_iter().map(Str::from).collect(),
            init_text: self.init_text.into_iter().map(Str::from).collect(),
            init_words: self.init_words.into_iter().map(Str::from).collect(),
            name: Str::from(self.name),
            negate: self.negate,
            path: Str::from(self.path),
            paths: self.paths.into_iter().map(Str::from).collect(),
            presets: Str::from(self.presets),
            root: Str::from(self.root),
            skip: Str::from(self.skip),
            skip_paths: Str::from(self.skip_paths),
            stdin: Str::from(self.stdin),
            stdout: Str::from(self.stdout),
            stdout_bytes: self.stdout_bytes,
            symbols: Str::from(self.symbols),
            terms: Str::from(self.terms),
            text: Str::from(self.text),
            type_words: self
                .type_words
                .into_iter()
                .map(|(from, to)| (Str::from(from), Str::from(to)))
                .collect(),
            words: Str::from(self.words),
        }
    }
}
