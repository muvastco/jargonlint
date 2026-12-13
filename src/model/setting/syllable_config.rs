#[derive(Debug)]
pub struct SyllableConfig {
    pub before_le: char,
    pub keep_before: Vec<char>,
    pub min_per_word: usize,
    pub plural_ends: Vec<char>,
    pub silent: char,
    pub vowels: Vec<char>,
}
