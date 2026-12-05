use crate::infra::{Deserialization, Memo, Parallelism};
use crate::models::{AppError, Lexer, RunError, Set, Str, SyntaxRules};
use crate::repos::SettingsRepo;

#[derive(Debug)]
pub struct ParserRepo;

impl ParserRepo {
    fn build(name: &str, rules: &SyntaxRules) -> AppError<Lexer> {
        let own: Vec<&str> = SettingsRepo::parsers()
            .iter()
            .filter(|&&(builtin, _text)| builtin == name)
            .map(|&(_name, text)| text)
            .chain(rules.parsers.get(name).map(AsRef::as_ref))
            .collect();
        if own.is_empty() {
            return Err(RunError::NoParser {
                language: Str::from(name),
            });
        }
        let sources: Vec<&str> = rules.parser.iter().map(AsRef::as_ref).chain(own).collect();
        Deserialization::lexer(name, &sources)
    }

    pub fn fetch<'memo>(
        lexers: &'memo Memo<Lexer>,
        language: &str,
        rules: &SyntaxRules,
    ) -> AppError<Option<&'memo Lexer>> {
        let alias = rules.files.get(Str::lowercase(language).as_ref());
        let tries: Vec<&str> = [Some(language), alias.map(AsRef::as_ref)]
            .into_iter()
            .flatten()
            .collect();
        let mut failed = None;
        let lexer = lexers.get(
            || {
                rules
                    .files
                    .values()
                    .chain(rules.parsers.keys())
                    .chain(rules.sniff.values().flatten().map(|(_find, parser)| parser))
                    .map(AsRef::as_ref)
                    .chain(SettingsRepo::parsers().iter().map(|&(name, _text)| name))
                    .map(Str::from)
                    .collect()
            },
            &tries,
            |name| {
                Self::build(name, rules)
                    .map_err(|error| failed = Some(error))
                    .ok()
            },
        );
        failed.map_or(Ok(lexer), Err)
    }

    pub fn fetch_all(
        lexers: &Memo<Lexer>,
        languages: Set<&str>,
        rules: &SyntaxRules,
    ) -> AppError<()> {
        Parallelism::map(languages.0.into_iter().collect(), |language| {
            Self::fetch(lexers, language, rules).map(|_lexer| ())
        })
        .into_iter()
        .collect()
    }
}
