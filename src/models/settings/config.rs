use crate::models::{Comments, Files, Output, Readability, Rules, Symbols, Syntax, Words};

#[derive(Debug)]
pub struct Config {
    pub comments: Comments,
    pub files: Files,
    pub output: Output,
    pub readability: Readability,
    pub rules: Rules,
    pub symbols: Symbols,
    pub syntax: Syntax,
    pub words: Words,
}
