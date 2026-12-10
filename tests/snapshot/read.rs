use std::fs;
use std::path::Path;

use googletest::prelude::*;
use jargonlint::Str;

pub(crate) fn read(path: &Path) -> Result<Str> {
    Str::from_utf8(fs::read(path).or_fail()?).or_fail()
}
