use serde::Deserialize;

use crate::infra::comments_schema::CommentsSchema;
use crate::infra::files_schema::FilesSchema;
use crate::infra::output_schema::OutputSchema;
use crate::infra::readability_schema::ReadabilitySchema;
use crate::infra::rules_schema::RulesSchema;
use crate::infra::symbols_schema::SymbolsSchema;
use crate::infra::syntax_schema::SyntaxSchema;
use crate::infra::words_schema::WordsSchema;
use crate::models::{Config, Str};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ConfigSchema<Parser> {
    comments: CommentsSchema,
    files: FilesSchema,
    output: OutputSchema,
    readability: ReadabilitySchema,
    rules: RulesSchema<Parser>,
    symbols: SymbolsSchema,
    syntax: SyntaxSchema,
    words: WordsSchema,
}

impl<Parser> ConfigSchema<Parser> {
    pub(crate) fn into_config(self, text: fn(&Parser) -> Option<Str>) -> Config {
        Config {
            comments: self.comments.into_comments(),
            files: self.files.into_files(),
            output: self.output.into_output(),
            readability: self.readability.into_readability(),
            rules: self.rules.into_rules(text),
            symbols: self.symbols.into_symbols(),
            syntax: self.syntax.into_syntax(),
            words: self.words.into_words(),
        }
    }
}
