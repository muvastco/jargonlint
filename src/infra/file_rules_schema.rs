use serde::Deserialize;

use crate::model::{FileRuleSet, Str};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct FileRulesSchema {
    allowed: Box<str>,
    byte_order_mark: char,
    check: Box<str>,
    config: Box<str>,
    git: Box<str>,
    grade: Box<str>,
    init_grade: Vec<Box<str>>,
    init_skip: Vec<Box<str>>,
    init_symbols: Vec<Box<str>>,
    init_text: Vec<Box<str>>,
    negate: char,
    paths: Vec<Box<str>>,
    root: Box<str>,
    skip: Box<str>,
    stdin: Box<str>,
    stdout: Box<str>,
    symbols: Box<str>,
    text: Box<str>,
    words: Box<str>,
}

impl FileRulesSchema {
    pub(crate) fn into_file_rules(self) -> FileRuleSet {
        FileRuleSet {
            allowed: Str::from(self.allowed),
            byte_order_mark: self.byte_order_mark,
            check: Str::from(self.check),
            config: Str::from(self.config),
            git: Str::from(self.git),
            grade: Str::from(self.grade),
            init_grade: self.init_grade.into_iter().map(Str::from).collect(),
            init_skip: self.init_skip.into_iter().map(Str::from).collect(),
            init_symbols: self.init_symbols.into_iter().map(Str::from).collect(),
            init_text: self.init_text.into_iter().map(Str::from).collect(),
            negate: self.negate,
            paths: self.paths.into_iter().map(Str::from).collect(),
            root: Str::from(self.root),
            skip: Str::from(self.skip),
            stdin: Str::from(self.stdin),
            stdout: Str::from(self.stdout),
            symbols: Str::from(self.symbols),
            text: Str::from(self.text),
            words: Str::from(self.words),
        }
    }
}
