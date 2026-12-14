use crate::model::{AppError, FileConfig, SkipConfig, Source};
use crate::repo::io::{Storage, WalkTree};
use crate::shared::{Display, FilePath, NonZeroUsize, PathBuf, PickTree, Str};

#[derive(Debug)]
pub struct FileRepo;

impl FileRepo {
    pub(crate) fn absolute(path: PathBuf) -> FilePath {
        Storage::absolute(path)
    }

    pub(crate) fn create(source: Source) -> AppError<FilePath> {
        Storage::create(source.path, &source.text)
    }

    pub(crate) fn exe() -> AppError<FilePath> {
        Storage::exe()
    }

    pub(crate) fn exists(path: &FilePath) -> bool {
        Storage::exists(path)
    }

    pub(crate) fn find_config(name: &str, git: &str) -> AppError<Option<PathBuf>> {
        Storage::find_config(name, git)
    }

    pub fn here() -> FilePath {
        Storage::here()
    }

    pub(crate) fn is_link(path: &FilePath) -> bool {
        Storage::is_link(path)
    }

    pub(crate) fn move_into_config(config: PathBuf) -> AppError<(PathBuf, Option<PathBuf>)> {
        Storage::move_into_config(config)
    }

    pub(crate) fn names(
        exclude: PickTree,
        include: &PickTree,
        settings: (&FileConfig, &SkipConfig, NonZeroUsize),
        paths: &[FilePath],
    ) -> AppError<Vec<(FilePath, bool)>> {
        WalkTree::names(exclude, include, settings, paths)
    }

    pub(crate) fn read(path: FilePath) -> AppError<Source> {
        Storage::read(path)
    }

    pub(crate) fn read_if_text(
        path: FilePath,
        bom: char,
        binary_bytes: usize,
    ) -> AppError<Option<Source>> {
        Storage::read_if_text(path, bom, binary_bytes)
    }

    pub(crate) fn read_or_empty(path: FilePath) -> AppError<Source> {
        Storage::read_or_empty(path)
    }

    pub(crate) fn read_text(
        path: FilePath,
        bom: char,
        binary_bytes: usize,
    ) -> AppError<Option<Source>> {
        Storage::read_text(path, bom, binary_bytes)
    }

    pub(crate) fn roots(paths: &[Str]) -> AppError<Vec<FilePath>> {
        Storage::roots(paths)
    }

    pub(crate) fn same(path: &FilePath, other: &FilePath) -> bool {
        Storage::same(path, other)
    }

    pub(crate) fn save(source: Source) -> AppError<()> {
        Storage::save(source.path, &source.text)
    }

    pub(crate) fn walk(
        exclude: PickTree,
        picks: &[PickTree],
        settings: (&FileConfig, &SkipConfig, NonZeroUsize),
        paths: &[FilePath],
    ) -> AppError<Vec<FilePath>> {
        WalkTree::walk(exclude, picks, settings, paths)
    }

    pub(crate) fn write<Text>(path: FilePath, text: &Text) -> AppError<()>
    where
        Text: Display,
    {
        Storage::write(path, text)
    }
}
