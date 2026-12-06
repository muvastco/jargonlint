use serde::Deserialize;

use crate::model::{FileRuleSet, Str};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct FileRulesSchema {
    allowed: Box<str>,
    byte_order_mark: char,
    config: Box<str>,
    files: Box<str>,
    include: Box<str>,
    init_files: Vec<Box<str>>,
    init_readability: Vec<Box<str>>,
    init_symbols: Vec<Box<str>>,
    negate: char,
    paths: Vec<Box<str>>,
    readability: Box<str>,
    root: Box<str>,
    skip: Box<str>,
    stdin: Box<str>,
    stdout: Box<str>,
    symbols: Box<str>,
    words: Box<str>,
}

impl FileRulesSchema {
    pub(crate) fn into_file_rules(self) -> FileRuleSet {
        FileRuleSet {
            allowed: Str::from(self.allowed),
            byte_order_mark: self.byte_order_mark,
            config: Str::from(self.config),
            files: Str::from(self.files),
            include: Str::from(self.include),
            init_files: self.init_files.into_iter().map(Str::from).collect(),
            init_readability: self.init_readability.into_iter().map(Str::from).collect(),
            init_symbols: self.init_symbols.into_iter().map(Str::from).collect(),
            negate: self.negate,
            paths: self.paths.into_iter().map(Str::from).collect(),
            readability: Str::from(self.readability),
            root: Str::from(self.root),
            skip: Str::from(self.skip),
            stdin: Str::from(self.stdin),
            stdout: Str::from(self.stdout),
            symbols: Str::from(self.symbols),
            words: Str::from(self.words),
        }
    }
}
