use std::path;

use ignore::overrides::{Override, OverrideBuilder};

use crate::model::{AppError, FileRuleSet, RunError};
use crate::shared::{Cause, FilePath, Str, StrBuf};

#[derive(Debug)]
pub struct PickTree(Override);

impl PickTree {
    pub(crate) fn error(source: ignore::Error) -> RunError {
        RunError::Walk {
            source: Cause(Box::new(source)),
        }
    }

    pub(crate) fn globs(self) -> Override {
        self.0
    }

    pub fn matches(&self, path: &FilePath) -> bool {
        self.0.matched(&path.0, false).is_whitelist()
    }

    pub fn new(files: &FileRuleSet, include: &[Str], exclude: &[Str]) -> AppError<Self> {
        let root = path::absolute(files.root.as_ref()).map_err(|source| RunError::Walk {
            source: Cause(Box::new(source)),
        })?;
        let mut builder = OverrideBuilder::new(root);
        for glob in include {
            let _: &mut OverrideBuilder = builder.add(glob).map_err(Self::error)?;
        }
        for glob in exclude {
            let mut pattern = StrBuf::new();
            pattern.push(files.negate);
            pattern.push_str(glob);
            let _: &mut OverrideBuilder = builder.add(pattern.as_str()).map_err(Self::error)?;
        }
        Ok(Self(builder.build().map_err(Self::error)?))
    }
}
