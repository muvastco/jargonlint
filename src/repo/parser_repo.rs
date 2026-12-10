use crate::model::{AppError, Lexer, RunError, Set, Str, SyntaxRuleSet};
use crate::repo::SettingsRepo;
use crate::shared::{Deserialization, Memo, NonZeroUsize, Parallelism};

#[derive(Debug)]
pub struct ParserRepo;

impl ParserRepo {
    fn build(name: &str, rules: &SyntaxRuleSet) -> AppError<Lexer> {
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
        rules: &SyntaxRuleSet,
    ) -> AppError<Option<&'memo Lexer>> {
        let mut failed = None;
        let lexer = lexers.get(
            || {
                rules
                    .files
                    .values()
                    .chain(rules.parsers.keys())
                    .chain(rules.sniff.values().flatten().map(|sniff| &sniff.parser))
                    .map(AsRef::as_ref)
                    .chain(SettingsRepo::parsers().iter().map(|&(name, _text)| name))
                    .map(Str::from)
                    .collect()
            },
            (language, || {
                rules
                    .files
                    .get(Str::lowercase(language).as_ref())
                    .map(AsRef::as_ref)
            }),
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
        rules: &SyntaxRuleSet,
        threads: NonZeroUsize,
    ) -> AppError<()> {
        Parallelism::map(threads, languages.0.into_iter().collect(), |language| {
            Self::fetch(lexers, language, rules).map(|_lexer| ())
        })
        .into_iter()
        .collect()
    }
}
