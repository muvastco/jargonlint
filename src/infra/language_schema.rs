use serde::Deserialize;

use crate::infra::languages::Lexer;
use crate::infra::pattern_schema::PatternSchema;
use crate::infra::region_schema::RegionSchema;
use crate::models::{Set, Str};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct LanguageSchema {
    braces: Option<(Box<str>, Box<str>)>,
    identifier: Box<str>,
    keyword: Box<str>,
    #[serde(default)]
    keywords: Vec<Box<str>>,
    member: Option<Box<str>>,
    #[serde(default)]
    regions: Vec<RegionSchema>,
    require: Option<PatternSchema>,
    tokens: Vec<Box<str>>,
    word: Option<PatternSchema>,
}

impl LanguageSchema {
    pub(crate) fn into_lexer(self) -> Option<Lexer> {
        let index = |name: &str| self.tokens.iter().position(|token| token.as_ref() == name);
        let identifier = index(&self.identifier)?;
        let keyword = index(&self.keyword)?;
        let regions = self
            .regions
            .into_iter()
            .map(|region| region.into_region(&self.tokens))
            .collect::<Option<Vec<_>>>()?;
        Some(Lexer {
            braces: self
                .braces
                .map(|(open, close)| (Str::from(open), Str::from(close))),
            identifier,
            keyword,
            keywords: Set(self.keywords.into_iter().map(Str::from).collect()),
            member: self.member.map(Str::from),
            regions,
            require: self.require.map(PatternSchema::into_pattern),
            tokens: self.tokens.into_iter().map(Str::from).collect(),
            word: self.word.map(PatternSchema::into_pattern),
        })
    }
}
