use core::cmp::Reverse;
use core::num::NonZeroUsize;
use std::fs;
use std::path::{self, PathBuf};
use std::sync::Mutex;

use ignore::{DirEntry, WalkBuilder, WalkState};

use crate::model::{AppError, FileRuleSet, RunError, SkipConfig};
use crate::repo::io::Storage;
use crate::shared::{FilePath, PickTree, Set, Str};

#[derive(Debug)]
pub(crate) struct WalkTree;

impl WalkTree {
    fn entries<Found, Pick>(
        exclude: PickTree,
        (files, config, threads): (&FileRuleSet, &SkipConfig, NonZeroUsize),
        paths: &[FilePath],
        pick: Pick,
    ) -> AppError<Vec<Found>>
    where
        Found: Send,
        Pick: Fn(DirEntry) -> AppError<Option<Found>> + Sync,
    {
        let Some((first, rest)) = paths.split_first() else {
            return Ok(Vec::with_capacity(usize::MIN));
        };
        let mut walk = WalkBuilder::new(&first.0);
        for path in rest {
            let _: &mut WalkBuilder = walk.add(&path.0);
        }
        let gitignore = config.gitignored;
        let skip = Str::from(files.git.as_ref());
        let found = Mutex::new(Vec::with_capacity(usize::MIN));
        let failed = Mutex::new(None);
        walk.hidden(false)
            .git_ignore(gitignore)
            .git_global(gitignore)
            .git_exclude(gitignore)
            .filter_entry(move |entry| entry.file_name() != skip.as_ref())
            .overrides(exclude.globs())
            .threads(threads.get())
            .build_parallel()
            .run(|| {
                let (pick, found, failed) = (&pick, &found, &failed);
                Box::new(move |entry| {
                    match entry.map_err(PickTree::error).and_then(pick) {
                        Ok(None) => {}
                        Ok(Some(one)) => {
                            if let Ok(mut all) = found.lock() {
                                all.push(one);
                            }
                        }
                        Err(error) => {
                            if let Ok(mut kept) = failed.lock() {
                                let _: &mut RunError = kept.get_or_insert(error);
                            }
                            return WalkState::Quit;
                        }
                    }
                    WalkState::Continue
                })
            });
        if let Some(error) = failed.into_inner().ok().flatten() {
            return Err(error);
        }
        Ok(match found.into_inner() {
            Ok(all) => all,
            Err(broken) => broken.into_inner(),
        })
    }

    fn first<Found, Picked>(found: &mut Vec<Found>, path: Picked)
    where
        Picked: Fn(&Found) -> &FilePath,
    {
        let mut seen: Set<PathBuf> = Set::new();
        found.retain(|one| path::absolute(&path(one).0).is_ok_and(|full| seen.0.insert(full)));
    }

    pub(crate) fn names(
        exclude: PickTree,
        include: &PickTree,
        settings: (&FileRuleSet, &SkipConfig, NonZeroUsize),
        paths: &[FilePath],
    ) -> AppError<Vec<(FilePath, bool)>> {
        let mut found = Self::entries(exclude, settings, paths, |entry| {
            if entry.depth() == usize::MIN {
                return Ok(None);
            }
            let folder = entry.file_type().is_some_and(|kind| kind.is_dir());
            let path = FilePath(entry.into_path());
            Ok(include.matches(&path).then_some((path, folder)))
        })?;
        found.sort();
        Self::first(&mut found, |(path, _folder)| path);
        Ok(found)
    }

    pub(crate) fn walk(
        exclude: PickTree,
        picks: &[PickTree],
        settings: (&FileRuleSet, &SkipConfig, NonZeroUsize),
        paths: &[FilePath],
    ) -> AppError<Vec<FilePath>> {
        let (_files, config, _threads) = settings;
        let mut found = Self::entries(exclude, settings, paths, |entry| {
            let named = entry.depth() == usize::MIN;
            let mut metadata = entry.metadata().map_err(PickTree::error)?;
            if entry.path_is_symlink() || metadata.is_symlink() {
                let Ok(target) = fs::metadata(entry.path()) else {
                    return Ok(None);
                };
                if !Storage::inside(&FilePath(entry.path().to_path_buf()), paths) {
                    return Ok(None);
                }
                metadata = target;
            }
            if !metadata.is_file() {
                return Ok(None);
            }
            let bytes = metadata.len();
            if bytes < config.smaller_than_bytes || bytes > config.larger_than_bytes {
                return Ok(None);
            }
            let path = FilePath(entry.into_path());
            Ok((named || picks.iter().any(|pick| pick.matches(&path)))
                .then_some((Reverse(bytes), path)))
        })?;
        found.sort();
        Self::first(&mut found, |(_bytes, path)| path);
        Ok(found.into_iter().map(|(_bytes, path)| path).collect())
    }
}
