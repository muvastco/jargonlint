use crate::model::{AppError, Lexer, RunError, Syntax};
use crate::repo::SettingsRepo;
use crate::shared::{Deserialization, Memo, NonZeroUsize, Parallelism, Set, Str};

#[derive(Debug)]
pub struct ParserRepo;

impl ParserRepo {
    fn build(name: &str, syntax: &Syntax) -> AppError<Lexer> {
        let own: Vec<&str> = SettingsRepo::parsers()
            .iter()
            .filter(|&&(builtin, _text)| builtin == name)
            .map(|&(_name, text)| text)
            .chain(syntax.parsers.get(name).map(AsRef::as_ref))
            .collect();
        if own.is_empty() {
            return Err(RunError::NoParser {
                language: Str::from(name),
            });
        }
        let sources: Vec<&str> = syntax.parser.iter().map(AsRef::as_ref).chain(own).collect();
        Deserialization::lexer(name, &sources)
    }

    pub fn fetch<'memo>(
        lexers: &'memo Memo<Lexer>,
        language: &str,
        syntax: &Syntax,
    ) -> AppError<Option<&'memo Lexer>> {
        let mut failed = None;
        let lexer = lexers.get(
            || {
                syntax
                    .files
                    .values()
                    .chain(syntax.parsers.keys())
                    .chain(syntax.sniff.values().flatten().map(|sniff| &sniff.parser))
                    .map(AsRef::as_ref)
                    .chain(SettingsRepo::parsers().iter().map(|&(name, _text)| name))
                    .map(Str::from)
                    .collect()
            },
            (language, || {
                syntax
                    .files
                    .get(Str::lowercase(language).as_ref())
                    .map(AsRef::as_ref)
            }),
            |name| {
                Self::build(name, syntax)
                    .map_err(|error| failed = Some(error))
                    .ok()
            },
        );
        failed.map_or(Ok(lexer), Err)
    }

    pub fn fetch_all(
        lexers: &Memo<Lexer>,
        languages: Set<&str>,
        syntax: &Syntax,
        threads: NonZeroUsize,
    ) -> AppError<()> {
        Parallelism::map(threads, languages.0.into_iter().collect(), |language| {
            Self::fetch(lexers, language, syntax).map(|_lexer| ())
        })
        .into_iter()
        .collect()
    }
}
