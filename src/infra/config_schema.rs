use core::fmt::Write as _;

use serde::de::Error as _;
use serde::{Deserialize, Deserializer};

use std::collections::HashMap;

use crate::models::{
    Builtin, Config, FileRules, Files, Format, Formulas, Num, Output, PruneRules, Readability,
    Rules, SpanKind, Str, StrBuf, SyllableRules, Symbols, Syntax, SyntaxRules, TextPattern,
    TextRules, Words,
};

impl<'de> Deserialize<'de> for Builtin {
    fn deserialize<De>(deserializer: De) -> Result<Self, De::Error>
    where
        De: Deserializer<'de>,
    {
        BuiltinSchema::deserialize(deserializer)
    }
}

#[derive(Deserialize)]
#[serde(remote = "Builtin")]
struct BuiltinSchema {
    exit_failed: u8,
    files: FileRules,
}

impl<'de> Deserialize<'de> for Config {
    fn deserialize<De>(deserializer: De) -> Result<Self, De::Error>
    where
        De: Deserializer<'de>,
    {
        ConfigSchema::deserialize(deserializer)
    }
}

#[derive(Deserialize)]
#[serde(remote = "Config", deny_unknown_fields)]
struct ConfigSchema {
    files: Files,
    output: Output,
    readability: Readability,
    rules: Rules,
    symbols: Symbols,
    syntax: Syntax,
    words: Words,
}

impl<'de> Deserialize<'de> for FileRules {
    fn deserialize<De>(deserializer: De) -> Result<Self, De::Error>
    where
        De: Deserializer<'de>,
    {
        FileRulesSchema::deserialize(deserializer)
    }
}

#[derive(Deserialize)]
#[serde(remote = "FileRules", deny_unknown_fields)]
struct FileRulesSchema {
    allowed: Str,
    config: Str,
    files: Str,
    include: Str,
    init_files: Vec<Str>,
    init_readability: Vec<Str>,
    init_symbols: Vec<Str>,
    negate: char,
    paths: Vec<Str>,
    readability: Str,
    root: Str,
    skip: Str,
    stdin: Str,
    stdout: Str,
    symbols: Str,
    words: Str,
}

impl<'de> Deserialize<'de> for Files {
    fn deserialize<De>(deserializer: De) -> Result<Self, De::Error>
    where
        De: Deserializer<'de>,
    {
        FilesSchema::deserialize(deserializer)
    }
}

#[derive(Deserialize)]
#[serde(remote = "Files", deny_unknown_fields)]
struct FilesSchema {
    exclude: Vec<Str>,
    include: Vec<Str>,
    skip_gitignored: bool,
    skip_larger_than_bytes: u64,
    skip_smaller_than_bytes: u64,
}

impl<'de> Deserialize<'de> for Format {
    fn deserialize<De>(deserializer: De) -> Result<Self, De::Error>
    where
        De: Deserializer<'de>,
    {
        FormatSchema::deserialize(deserializer)
    }
}

#[derive(Deserialize)]
#[serde(remote = "Format", rename_all = "lowercase")]
enum FormatSchema {
    Compact,
    Stylish,
    Words,
    Unix,
}

impl<'de> Deserialize<'de> for Formulas {
    fn deserialize<De>(deserializer: De) -> Result<Self, De::Error>
    where
        De: Deserializer<'de>,
    {
        FormulasSchema::deserialize(deserializer)
    }
}

#[derive(Deserialize)]
#[serde(remote = "Formulas", deny_unknown_fields)]
struct FormulasSchema {
    ari_letters: Num,
    ari_offset: Num,
    ari_words: Num,
    coleman_letters: Num,
    coleman_offset: Num,
    coleman_words: Num,
    fog_weight: Num,
    kincaid_offset: Num,
    kincaid_syllables: Num,
    kincaid_words: Num,
    min_words: usize,
    percent: Num,
    polysyllable: usize,
    smog_offset: Num,
    smog_sample: Num,
    smog_weight: Num,
}

impl<'de> Deserialize<'de> for Num {
    fn deserialize<De>(deserializer: De) -> Result<Self, De::Error>
    where
        De: Deserializer<'de>,
    {
        let value = f64::deserialize(deserializer)?;
        let mut text = StrBuf::new();
        write!(text, "{value}").map_err(De::Error::custom)?;
        Self::finite(Some(value), || text.take()).map_err(De::Error::custom)
    }
}

impl<'de> Deserialize<'de> for Output {
    fn deserialize<De>(deserializer: De) -> Result<Self, De::Error>
    where
        De: Deserializer<'de>,
    {
        OutputSchema::deserialize(deserializer)
    }
}

#[derive(Deserialize)]
#[serde(remote = "Output", deny_unknown_fields)]
struct OutputSchema {
    cut_quotes_longer_than: usize,
    format: Format,
}

impl<'de> Deserialize<'de> for PruneRules {
    fn deserialize<De>(deserializer: De) -> Result<Self, De::Error>
    where
        De: Deserializer<'de>,
    {
        PruneRulesSchema::deserialize(deserializer)
    }
}

#[derive(Deserialize)]
#[serde(remote = "PruneRules", deny_unknown_fields)]
struct PruneRulesSchema {
    suffixes: Vec<Str>,
}

impl<'de> Deserialize<'de> for Readability {
    fn deserialize<De>(deserializer: De) -> Result<Self, De::Error>
    where
        De: Deserializer<'de>,
    {
        ReadabilitySchema::deserialize(deserializer)
    }
}

#[derive(Deserialize)]
#[serde(remote = "Readability", deny_unknown_fields)]
struct ReadabilitySchema {
    formulas_over_grade: usize,
    include: Vec<Str>,
    max_file_bytes: usize,
    max_grade: Num,
    max_negative_words: usize,
    max_words: usize,
    skip_sentences_shorter_than: usize,
}

impl<'de> Deserialize<'de> for Rules {
    fn deserialize<De>(deserializer: De) -> Result<Self, De::Error>
    where
        De: Deserializer<'de>,
    {
        RulesSchema::deserialize(deserializer)
    }
}

#[derive(Deserialize)]
#[serde(remote = "Rules", deny_unknown_fields)]
struct RulesSchema {
    exit_failed: u8,
    files: FileRules,
    formulas: Formulas,
    prune: PruneRules,
    rounding_scale: Num,
    syllables: SyllableRules,
    syntax: SyntaxRules,
    text: TextRules,
}

impl<'de> Deserialize<'de> for SpanKind {
    fn deserialize<De>(deserializer: De) -> Result<Self, De::Error>
    where
        De: Deserializer<'de>,
    {
        SpanKindSchema::deserialize(deserializer)
    }
}

#[derive(Deserialize)]
#[serde(remote = "SpanKind", rename_all = "lowercase")]
enum SpanKindSchema {
    Comment,
    Name,
    #[serde(rename = "string")]
    Quoted,
    Text,
}

impl<'de> Deserialize<'de> for Str {
    fn deserialize<De>(deserializer: De) -> Result<Self, De::Error>
    where
        De: Deserializer<'de>,
    {
        String::deserialize(deserializer).map(Self)
    }
}

impl<'de> Deserialize<'de> for SyllableRules {
    fn deserialize<De>(deserializer: De) -> Result<Self, De::Error>
    where
        De: Deserializer<'de>,
    {
        SyllableRulesSchema::deserialize(deserializer)
    }
}

#[derive(Deserialize)]
#[serde(remote = "SyllableRules", deny_unknown_fields)]
struct SyllableRulesSchema {
    before_le: char,
    keep_before: Vec<char>,
    min_per_word: usize,
    plural_ends: Vec<char>,
    silent: char,
    vowels: Vec<char>,
}

impl<'de> Deserialize<'de> for Symbols {
    fn deserialize<De>(deserializer: De) -> Result<Self, De::Error>
    where
        De: Deserializer<'de>,
    {
        SymbolsSchema::deserialize(deserializer)
    }
}

#[derive(Deserialize)]
#[serde(remote = "Symbols", deny_unknown_fields)]
struct SymbolsSchema {
    allowed: Vec<char>,
}

impl<'de> Deserialize<'de> for Syntax {
    fn deserialize<De>(deserializer: De) -> Result<Self, De::Error>
    where
        De: Deserializer<'de>,
    {
        SyntaxSchema::deserialize(deserializer)
    }
}

impl<'de> Deserialize<'de> for SyntaxRules {
    fn deserialize<De>(deserializer: De) -> Result<Self, De::Error>
    where
        De: Deserializer<'de>,
    {
        SyntaxRulesSchema::deserialize(deserializer)
    }
}

#[derive(Deserialize)]
#[serde(remote = "SyntaxRules", deny_unknown_fields)]
struct SyntaxRulesSchema {
    captures: HashMap<Str, SpanKind>,
    depth: usize,
    files: HashMap<Str, Str>,
    ignore: Vec<Str>,
    shebang: Str,
    split: char,
}

#[derive(Deserialize)]
#[serde(remote = "Syntax", deny_unknown_fields)]
struct SyntaxSchema {
    check: Vec<SpanKind>,
    grade: Vec<SpanKind>,
}

impl<'de> Deserialize<'de> for TextRules {
    fn deserialize<De>(deserializer: De) -> Result<Self, De::Error>
    where
        De: Deserializer<'de>,
    {
        TextRulesSchema::deserialize(deserializer)
    }
}

#[derive(Deserialize)]
#[serde(remote = "TextRules", deny_unknown_fields)]
struct TextRulesSchema {
    ellipsis: char,
    escape: char,
    first_col: usize,
    first_line: usize,
    heading: TextPattern,
    hide: Vec<TextPattern>,
    indent: Str,
    joiner: char,
    markup: Vec<TextPattern>,
    newline: char,
    negative_words: TextPattern,
    sentence_ends: Str,
    starts: TextPattern,
    word: TextPattern,
}

impl<'de> Deserialize<'de> for Words {
    fn deserialize<De>(deserializer: De) -> Result<Self, De::Error>
    where
        De: Deserializer<'de>,
    {
        WordsSchema::deserialize(deserializer)
    }
}

#[derive(Deserialize)]
#[serde(remote = "Words", deny_unknown_fields)]
struct WordsSchema {
    allowed: Vec<Str>,
    skip_longer_than: usize,
    skip_shorter_than: usize,
}
