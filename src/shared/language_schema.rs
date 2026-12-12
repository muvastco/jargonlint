use std::collections::BTreeMap;

use serde::Deserialize;

use crate::model::{AppError, Lexer, RunError};
use crate::shared::pattern_schema::PatternSchema;
use crate::shared::region_schema::RegionSchema;
use crate::shared::token_kind_schema::TokenKindSchema;
use crate::shared::{Pattern, Set, Str};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct LanguageSchema {
    braces: Option<(Box<str>, Box<str>)>,
    identifier: Box<str>,
    #[serde(default)]
    keep: BTreeMap<Box<str>, PatternSchema>,
    keyword: Box<str>,
    #[serde(default)]
    keywords: Vec<Box<str>>,
    member: Box<str>,
    #[serde(default)]
    regions: Vec<RegionSchema>,
    require: Option<PatternSchema>,
    tokens: BTreeMap<Box<str>, TokenKindSchema>,
    word: PatternSchema,
}

impl LanguageSchema {
    pub(crate) fn into_lexer(self, language: &str) -> AppError<Lexer> {
        let (tokens, kinds): (Vec<Box<str>>, Vec<_>) = self
            .tokens
            .into_iter()
            .map(|(name, kind)| (name, kind.into_kind()))
            .unzip();
        let token = |token: Str| RunError::Token {
            language: Str::from(language),
            token,
        };
        let identifier = RegionSchema::index(&tokens, &self.identifier).map_err(token)?;
        let keyword = RegionSchema::index(&tokens, &self.keyword).map_err(token)?;
        let regions = self
            .regions
            .into_iter()
            .map(|region| region.into_region(language, &tokens))
            .collect::<AppError<Vec<_>>>()?;
        Ok(Lexer {
            braces: self
                .braces
                .map(|(open, close)| (Str::from(open), Str::from(close))),
            identifier,
            keep: self.keep.into_values().map(Pattern::from).collect(),
            keyword,
            kinds,
            keywords: Set(self.keywords.into_iter().map(Str::from).collect()),
            member: Str::from(self.member),
            regions,
            require: self.require.map(Pattern::from),
            tokens: tokens.into_iter().map(Str::from).collect(),
            word: Pattern::from(self.word),
        })
    }
}
