use core::cmp::Reverse;

use std::path;

use ignore::overrides::{Override, OverrideBuilder};
use ignore::{Walk, WalkBuilder};

use crate::infra::Cause;
use crate::model::{AppError, FilePath, FileRuleSet, RunError, SkipConfig, Str, StrBuf};

#[derive(Debug)]
pub struct Traversal(Override);

impl Traversal {
    fn entries(self, files: &FileRuleSet, config: &SkipConfig, paths: &[FilePath]) -> Option<Walk> {
        let (first, rest) = paths.split_first()?;
        let mut walk = WalkBuilder::new(&first.0);
        for path in rest {
            let _: &mut WalkBuilder = walk.add(&path.0);
        }
        let gitignore = config.gitignored;
        let skip = Str::from(files.git.as_ref());
        Some(
            walk.hidden(false)
                .git_ignore(gitignore)
                .git_global(gitignore)
                .git_exclude(gitignore)
                .filter_entry(move |entry| entry.file_name() != skip.as_ref())
                .overrides(self.0)
                .build(),
        )
    }

    pub(crate) fn error(source: ignore::Error) -> RunError {
        RunError::Walk {
            source: Cause(Box::new(source)),
        }
    }

    pub fn matches(&self, path: &FilePath) -> bool {
        self.0.matched(&path.0, false).is_whitelist()
    }

    pub(crate) fn names(
        self,
        include: &Self,
        files: &FileRuleSet,
        config: &SkipConfig,
        paths: &[FilePath],
    ) -> AppError<Vec<(FilePath, bool)>> {
        let mut found = Vec::with_capacity(usize::MIN);
        let Some(entries) = self.entries(files, config, paths) else {
            return Ok(Vec::with_capacity(usize::MIN));
        };
        for entry in entries {
            let entry = entry.map_err(Self::error)?;
            if entry.depth() == usize::MIN {
                continue;
            }
            let folder = entry.file_type().is_some_and(|kind| kind.is_dir());
            let path = FilePath(entry.into_path());
            if include.matches(&path) {
                found.push((path, folder));
            }
        }
        found.sort();
        Ok(found)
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

    pub(crate) fn walk(
        self,
        picks: &[Self],
        files: &FileRuleSet,
        config: &SkipConfig,
        paths: &[FilePath],
    ) -> AppError<Vec<FilePath>> {
        let mut found = Vec::with_capacity(usize::MIN);
        let Some(entries) = self.entries(files, config, paths) else {
            return Ok(Vec::with_capacity(usize::MIN));
        };
        for entry in entries {
            let entry = entry.map_err(Self::error)?;
            let named = entry.depth() == usize::MIN;
            let file = entry.file_type().is_some_and(|kind| kind.is_file())
                || (entry.path_is_symlink() && entry.path().is_file());
            if file {
                let bytes = entry.metadata().map_err(Self::error)?.len();
                if bytes < config.smaller_than_bytes || bytes > config.larger_than_bytes {
                    continue;
                }
                let path = FilePath(entry.into_path());
                if named || picks.iter().any(|pick| pick.matches(&path)) {
                    found.push((bytes, path));
                }
            }
        }
        found.sort_by_key(|&(bytes, _)| Reverse(bytes));
        Ok(found.into_iter().map(|(_bytes, path)| path).collect())
    }
}
