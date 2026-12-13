use crate::domain::Parsing;
use crate::model::{AppError, Comment, CommentConfig, Lexer, Span, SpanKind, Syntax};
use crate::repo::ParserRepo;
use crate::shared::{FilePath, Memo, Str};

#[derive(Debug)]
pub struct ParseService;

impl ParseService {
    pub fn code(
        lexers: &Memo<Lexer>,
        path: &FilePath,
        (base, text): (&str, &str),
        syntax: &Syntax,
        comments: &CommentConfig,
    ) -> AppError<Vec<Str>> {
        let mut found = Vec::with_capacity(usize::MIN);
        if let Some(language) = Parsing::language(path, base, syntax)? {
            Self::code_in(
                lexers,
                language,
                text,
                syntax,
                comments,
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
        syntax: &Syntax,
        comments: &CommentConfig,
        found: &mut Vec<Str>,
        depth: usize,
    ) -> AppError<()> {
        let Some(lexer) = ParserRepo::fetch(lexers, language, syntax)? else {
            return Ok(());
        };
        for embed in Parsing::code(lexer, text, syntax, comments, found) {
            if let Some(next) = depth.checked_sub(usize::from(true)) {
                Self::code_in(
                    lexers,
                    &embed.language,
                    &embed.text,
                    syntax,
                    comments,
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
        syntax: &Syntax,
        comments: &CommentConfig,
    ) -> AppError<Vec<Comment>> {
        let mut found = Vec::with_capacity(usize::MIN);
        if let Some(language) = Parsing::language(path, text, syntax)? {
            Self::find(
                lexers,
                language,
                text,
                syntax,
                comments,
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
        syntax: &Syntax,
        comments: &CommentConfig,
        found: &mut Vec<Comment>,
        depth: usize,
    ) -> AppError<()> {
        let Some(lexer) = ParserRepo::fetch(lexers, language, syntax)? else {
            return Ok(());
        };
        for embed in Parsing::comments(lexer, text, syntax, comments, found) {
            if let Some(next) = depth.checked_sub(usize::from(true))
                && !embed
                    .kind
                    .is_some_and(|kind| comments.keep_inside.contains(&kind))
            {
                let mut inner = Vec::with_capacity(usize::MIN);
                Self::find(
                    lexers,
                    &embed.language,
                    &embed.text,
                    syntax,
                    comments,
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
        syntax: &Syntax,
        marks: &mut [Option<SpanKind>],
        depth: usize,
    ) -> AppError<()> {
        let Some(lexer) = ParserRepo::fetch(lexers, language, syntax)? else {
            return Ok(());
        };
        for embed in Parsing::marks(lexer, text, syntax, marks) {
            if let Some(next) = depth.checked_sub(usize::from(true)) {
                let mut found = vec![None; embed.text.len()];
                Self::mark(
                    lexers,
                    &embed.language,
                    &embed.text,
                    syntax,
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
        syntax: &Syntax,
    ) -> AppError<Vec<Span>> {
        let mut marks = vec![None; text.len()];
        if let Some(language) = Parsing::language(path, text, syntax)? {
            Self::mark(lexers, language, text, syntax, &mut marks, syntax.depth)?;
        }
        Ok(Parsing::spans(&marks, text))
    }
}
