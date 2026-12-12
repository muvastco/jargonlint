use std::collections::HashMap;

use googletest::prelude::*;
use jargonlint::{Merge, SettingsRepo, Tally, WordTreeRepo};

#[gtest]
fn merges_join_forms_and_shared_first_senses() -> Result<()> {
    let defaults = SettingsRepo::config().or_fail()?;
    let tally = Tally(HashMap::from([
        ("call", 4),
        ("content", 75),
        ("contents", 23),
        ("exclude", 19),
        ("find", 9),
        ("found", 4),
        ("hold", 30),
        ("keep", 40),
        ("launch", 2),
        ("name", 2),
        ("omit", 1),
    ]));
    let merges = tally.merges(WordTreeRepo::tree(), &defaults.prune);
    verify_that!(
        merges,
        elements_are![
            eq(&Merge {
                rewrites: 1,
                form: false,
                uses: vec![("exclude", 19), ("omit", 1)],
            }),
            eq(&Merge {
                rewrites: 23,
                form: true,
                uses: vec![("content", 75), ("contents", 23)],
            }),
        ]
    )
}
