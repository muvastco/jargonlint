pub mod agreement;

use std::fs;
use std::path::Path;

use googletest::prelude::*;
use jargonlint::{FilePath, Parsers, Str};

use crate::agreement::{Score, fluent_spans, lints, proven};

#[gtest]
fn each_fixture_agrees_with_the_oracle() -> Result<()> {
    let lints = lints().or_fail()?;
    let [ours, oracle] = &lints;
    let mut failed = Vec::new();
    for entry in fs::read_dir("tests/fixtures/syntax").or_fail()? {
        let path = entry.or_fail()?.path();
        let text = Str::from_utf8(fs::read(&path).or_fail()?).or_fail()?;
        let name = path.to_str().or_fail()?;
        let language = Parsers::language(&FilePath::from(name), &[], &ours.rules.syntax);
        let proven = proven(language.map_or("", |found| found)).or_fail()?;
        let mut score = Score::default();
        if language == Some("fluent") {
            score.add_spans(ours, name, &text, &fluent_spans(&text));
        } else {
            score.add([ours, oracle], name, &text, &proven);
        }
        if !score.passes() {
            failed.push(Str::from(Path::new(name).as_os_str().to_str().or_fail()?));
        }
    }
    verify_that!(failed, is_empty())
}
