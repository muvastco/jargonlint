use std::collections::BTreeMap;

use serde::Deserialize;

use crate::infra::pattern_schema::PatternSchema;
use crate::infra::region_schema::RegionSchema;
use crate::infra::token_kind_schema::TokenKindSchema;
use crate::models::{Lexer, Set, Str};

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
    pub(crate) fn into_lexer(self) -> Result<Lexer, Str> {
        let (tokens, kinds): (Vec<Box<str>>, Vec<_>) = self
            .tokens
            .into_iter()
            .map(|(name, kind)| (name, kind.into_kind()))
            .unzip();
        let identifier = RegionSchema::index(&tokens, &self.identifier)?;
        let keyword = RegionSchema::index(&tokens, &self.keyword)?;
        let regions = self
            .regions
            .into_iter()
            .map(|region| region.into_region(&tokens))
            .collect::<Result<Vec<_>, Str>>()?;
        Ok(Lexer {
            braces: self
                .braces
                .map(|(open, close)| (Str::from(open), Str::from(close))),
            identifier,
            keep: self
                .keep
                .into_values()
                .map(PatternSchema::into_pattern)
                .collect(),
            keyword,
            kinds,
            keywords: Set(self.keywords.into_iter().map(Str::from).collect()),
            member: Str::from(self.member),
            regions,
            require: self.require.map(PatternSchema::into_pattern),
            tokens: tokens.into_iter().map(Str::from).collect(),
            word: self.word.into_pattern(),
        })
    }
}
