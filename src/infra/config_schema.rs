use serde::Deserialize;

use crate::infra::files_schema::FilesSchema;
use crate::infra::output_schema::OutputSchema;
use crate::infra::readability_schema::ReadabilitySchema;
use crate::infra::rules_schema::RulesSchema;
use crate::infra::symbols_schema::SymbolsSchema;
use crate::infra::syntax_schema::SyntaxSchema;
use crate::infra::words_schema::WordsSchema;
use crate::models::Config;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ConfigSchema {
    files: FilesSchema,
    output: OutputSchema,
    readability: ReadabilitySchema,
    rules: RulesSchema,
    symbols: SymbolsSchema,
    syntax: SyntaxSchema,
    words: WordsSchema,
}

impl ConfigSchema {
    pub(crate) fn into_config(self) -> Config {
        Config {
            files: self.files.into_files(),
            output: self.output.into_output(),
            readability: self.readability.into_readability(),
            rules: self.rules.into_rules(),
            symbols: self.symbols.into_symbols(),
            syntax: self.syntax.into_syntax(),
            words: self.words.into_words(),
        }
    }
}
