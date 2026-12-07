use core::num::NonZeroUsize;

use serde::Deserialize;

use crate::infra::comments_schema::CommentsSchema;
use crate::infra::grade_schema::GradeSchema;
use crate::infra::output_schema::OutputSchema;
use crate::infra::path_schema::PathSchema;
use crate::infra::pick_schema::PickSchema;
use crate::infra::rules_schema::RulesSchema;
use crate::infra::skip_schema::SkipSchema;
use crate::infra::symbols_schema::SymbolsSchema;
use crate::infra::syntax_schema::SyntaxSchema;
use crate::infra::words_schema::WordsSchema;
use crate::model::{Config, Str};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ConfigSchema<Parser> {
    comments: CommentsSchema,
    grade: GradeSchema,
    name: PickSchema,
    output: OutputSchema,
    path: PathSchema,
    rules: RulesSchema<Parser>,
    skip: SkipSchema,
    symbols: SymbolsSchema,
    syntax: SyntaxSchema,
    text: PickSchema,
    threads: NonZeroUsize,
    words: WordsSchema,
}

impl<Parser> ConfigSchema<Parser> {
    pub(crate) fn into_config(self, text: fn(&Parser) -> Option<Str>) -> Config {
        Config {
            comments: self.comments.into_comments(),
            grade: self.grade.into_grade(),
            name: self.name.into_pick(),
            output: self.output.into_output(),
            path: self.path.into_path(),
            rules: self.rules.into_rules(text),
            skip: self.skip.into_skip(),
            symbols: self.symbols.into_symbols(),
            syntax: self.syntax.into_syntax(),
            text: self.text.into_pick(),
            threads: self.threads,
            words: self.words.into_words(),
        }
    }
}
