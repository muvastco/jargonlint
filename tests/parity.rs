pub mod agreement;

use std::fs;

use googletest::prelude::*;
use jargonlint::Str;

use crate::agreement::{Score, language, lint, snapshot, word_kinds};

#[gtest]
fn each_fixture_agrees_with_its_spec() -> Result<()> {
    let lint = lint().or_fail()?;
    let ours = &lint;
    let mut failed = Vec::new();
    for entry in fs::read_dir("tests/fixtures/syntax").or_fail()? {
        let path = entry.or_fail()?.path();
        let text = Str::from_utf8(fs::read(&path).or_fail()?).or_fail()?;
        let name = path.to_str().or_fail()?;
        let file = path.file_name().or_fail()?.to_str().or_fail()?;
        let language = language(ours, name, &text).or_fail()?;
        let snapshot = snapshot(language).or_fail()?;
        let fixture = snapshot
            .fixture
            .iter()
            .find(|each| each.path.as_ref() == file)
            .or_fail()?;
        let spec = fixture.decode().or_fail()?;
        let fresh = word_kinds(ours, name, &text)
            .or_fail()?
            .iter()
            .map(|&(_line, word, _kind)| word)
            .eq(spec.iter().map(|&(_line, word, _kind)| word));
        let mut score = Score::default();
        score.add_kinds(ours, name, &text, spec).or_fail()?;
        if !fresh || !score.passes() {
            failed.push(Str::from(file));
        }
    }
    verify_that!(failed, is_empty())
}
