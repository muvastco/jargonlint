use crate::models::Str;

#[derive(Debug)]
pub enum Lexeme {
    Embed {
        start: usize,
        end: usize,
        holes: Vec<(usize, usize)>,
        language: Str,
    },
    Token {
        start: usize,
        end: usize,
        index: usize,
    },
}
