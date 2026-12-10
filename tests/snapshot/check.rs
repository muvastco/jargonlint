use std::env;
use std::fs;
use std::path::Path;

use googletest::prelude::*;
use jargonlint::StrBuf;

use super::read;

pub(crate) fn check(path: &Path, want: &StrBuf) -> Result<()> {
    if env::var_os("JARGONLINT_UPDATE_SNAPSHOTS").is_some() {
        fs::write(path, want.as_str()).or_fail()?;
    }
    verify_that!(read(path)?.as_ref(), eq(want.as_str()))
}
