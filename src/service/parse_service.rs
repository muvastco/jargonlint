use crate::domain::Parsing;
use crate::model::{
    AppError, Comment, CommentRuleSet, FilePath, Lexer, Span, SpanKind, Str, SyntaxRuleSet,
};
use crate::repo::ParserRepo;
use crate::shared::Memo;

#[derive(Debug)]
pub struct ParseService;

impl ParseService {
    pub fn code(
        lexers: &Memo<Lexer>,
        path: &FilePath,
        text: &str,
        syntax: &SyntaxRuleSet,
        rules: &CommentRuleSet,
    ) -> AppError<Vec<Str>> {
        let mut found = Vec::with_capacity(usize::MIN);
        if let Some(language) = Parsing::language(path, text, syntax)? {
            Self::code_in(
                lexers,
                language,
                text,
                syntax,
                rules,
                &mut found,
                syntax.depth,
            )?;
        }
        Ok(found)
    }

    fn code_in(
        lexers: &Memo<Lexer>,
        language: &str,
        text: &str,
        syntax: &SyntaxRuleSet,
        rules: &CommentRuleSet,
        found: &mut Vec<Str>,
        depth: usize,
    ) -> AppError<()> {
        let Some(lexer) = ParserRepo::fetch(lexers, language, syntax)? else {
            return Ok(());
        };
        for embed in Parsing::code(lexer, text, syntax, rules, found) {
            if let Some(next) = depth.checked_sub(usize::from(true)) {
                Self::code_in(
                    lexers,
                    &embed.language,
                    &embed.text,
                    syntax,
                    rules,
                    found,
                    next,
                )?;
            }
        }
        Ok(())
    }

    pub fn comments(
        lexers: &Memo<Lexer>,
        path: &FilePath,
        text: &str,
        syntax: &SyntaxRuleSet,
        rules: &CommentRuleSet,
    ) -> AppError<Vec<Comment>> {
        let mut found = Vec::with_capacity(usize::MIN);
        if let Some(language) = Parsing::language(path, text, syntax)? {
            Self::find(
                lexers,
                language,
                text,
                syntax,
                rules,
                &mut found,
                syntax.depth,
            )?;
        }
        Ok(found)
    }

    fn find(
        lexers: &Memo<Lexer>,
        language: &str,
        text: &str,
        syntax: &SyntaxRuleSet,
        rules: &CommentRuleSet,
        found: &mut Vec<Comment>,
        depth: usize,
    ) -> AppError<()> {
        let Some(lexer) = ParserRepo::fetch(lexers, language, syntax)? else {
            return Ok(());
        };
        for embed in Parsing::comments(lexer, text, syntax, rules, found) {
            if let Some(next) = depth.checked_sub(usize::from(true))
                && !embed
                    .kind
                    .is_some_and(|kind| rules.keep_inside.contains(&kind))
            {
                let mut inner = Vec::with_capacity(usize::MIN);
                Self::find(
                    lexers,
                    &embed.language,
                    &embed.text,
                    syntax,
                    rules,
                    &mut inner,
                    next,
                )?;
                Parsing::place(&embed.places, inner, found);
            }
        }
        Ok(())
    }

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
        if let Some(language) = Parsing::language(path, text, rules)? {
            Self::mark(lexers, language, text, rules, &mut marks, rules.depth)?;
        }
        Ok(Parsing::spans(&marks, text))
    }
}
