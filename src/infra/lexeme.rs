#[derive(Debug)]
pub enum Lexeme<'lexer> {
    Embed {
        start: usize,
        end: usize,
        holes: Vec<(usize, usize)>,
        language: &'lexer str,
    },
    Token {
        start: usize,
        end: usize,
        index: usize,
    },
}
