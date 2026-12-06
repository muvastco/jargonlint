use crate::domain::Parsing;
use crate::infra::Memo;
use crate::model::{AppError, FilePath, Lexer, Span, SpanKind, SyntaxRuleSet};
use crate::repo::ParserRepo;

#[derive(Debug)]
pub struct ParseService;

impl ParseService {
    fn mark(
        lexers: &Memo<Lexer>,
        language: &str,
        text: &str,
        rules: &SyntaxRuleSet,
        marks: &mut [Option<SpanKind>],
        depth: usize,
    ) -> AppError<()> {
        let Some(lexer) = ParserRepo::fetch(lexers, language, rules)? else {
            return Ok(());
        };
        for embed in Parsing::marks(lexer, text, rules, marks) {
            if let Some(next) = depth.checked_sub(usize::from(true)) {
                let mut found = vec![None; embed.text.len()];
                Self::mark(
                    lexers,
                    &embed.language,
                    &embed.text,
                    rules,
                    &mut found,
                    next,
                )?;
                Parsing::fill(marks, embed.places, found);
            }
        }
        Ok(())
    }

    pub fn spans(
        lexers: &Memo<Lexer>,
        path: &FilePath,
        text: &str,
        rules: &SyntaxRuleSet,
    ) -> AppError<Vec<Span>> {
        let mut marks = vec![None; text.len()];
        if let Some(language) = Parsing::language(path, text, rules) {
            Self::mark(lexers, language, text, rules, &mut marks, rules.depth)?;
        }
        Ok(Parsing::spans(&marks, text))
    }
}
