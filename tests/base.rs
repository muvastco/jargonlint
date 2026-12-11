use googletest::prelude::*;
use jargonlint::WordRepo;

#[gtest]
fn base_words_are_sorted_lowercase_letters() -> Result<()> {
    let words: Vec<&str> = WordRepo::base().lines().collect();
    verify_that!(words.len(), gt(14_000_usize))?;
    verify_that!(
        words.windows(2).all(|pair| pair.first() < pair.last()),
        eq(true)
    )?;
    verify_that!(
        words
            .iter()
            .all(|word| !word.is_empty()
                && word.chars().all(|ch| ch.is_ascii_lowercase() || ch == '\'')),
        eq(true)
    )
}

#[gtest]
fn base_words_hold_12dicts_and_cspell_words() -> Result<()> {
    let words: Vec<&str> = WordRepo::base().lines().collect();
    let plain = include_str!("../assets/12dicts/words.txt");
    verify_that!(
        plain.lines().all(|word| words.binary_search(&word).is_ok()),
        eq(true)
    )?;
    verify_that!(
        ["config", "schema"]
            .iter()
            .all(|word| words.binary_search(word).is_ok()),
        eq(true)
    )
}
