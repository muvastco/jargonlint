pub mod agreement;

use googletest::prelude::*;
use jargonlint::Str;

use crate::agreement::{divergences, lint};

#[gtest]
fn each_divergence_is_proven() -> Result<()> {
    let ours = lint().or_fail()?;
    let mut failed = Vec::with_capacity(usize::MIN);
    for each in divergences().or_fail()? {
        if each.proven(&ours) != Some(true) {
            failed.push(Str::from(each.word()));
        }
    }
    verify_that!(failed, is_empty())
}
