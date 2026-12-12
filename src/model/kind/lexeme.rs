use crate::shared::Str;

#[derive(Debug)]
pub enum Lexeme {
    Embed {
        start: usize,
        end: usize,
        holes: Vec<(usize, usize)>,
        language: Str,
        token: Option<usize>,
    },
    Token {
        start: usize,
        end: usize,
        index: usize,
    },
}
