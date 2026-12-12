use core::num::NonZeroUsize;

use serde::Deserialize;

use crate::model::Config;
use crate::shared::Str;
use crate::shared::comments_schema::CommentsSchema;
use crate::shared::grade_schema::GradeSchema;
use crate::shared::output_schema::OutputSchema;
use crate::shared::path_schema::PathSchema;
use crate::shared::pick_schema::PickSchema;
use crate::shared::rules_schema::RulesSchema;
use crate::shared::skip_schema::SkipSchema;
use crate::shared::symbols_schema::SymbolsSchema;
use crate::shared::syntax_schema::SyntaxSchema;
use crate::shared::words_schema::WordsSchema;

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
