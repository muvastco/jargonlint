pub mod agreement;

use googletest::prelude::*;
use jargonlint::Str;

use crate::agreement::{divergences, lints};

#[gtest]
fn each_divergence_is_proven() -> Result<()> {
    let lints = lints().or_fail()?;
    let [ours, oracle] = &lints;
    let mut failed = Vec::new();
    for each in divergences().or_fail()? {
        if each.proven([ours, oracle]) != Some(true) {
            failed.push(Str::from(each.word()));
        }
    }
    verify_that!(failed, is_empty())
}
