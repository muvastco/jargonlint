use crate::model::{AppError, FileRuleSet, SkipConfig, Source};
use crate::shared::{Display, FilePath, NonZeroUsize, PathBuf, Traversal};

#[derive(Debug)]
pub struct FileRepo;

impl FileRepo {
    pub(crate) fn create(source: Source) -> AppError<FilePath> {
        source.path.create(&source.text)
    }

    pub(crate) fn find_config(name: &str, git: &str) -> AppError<Option<PathBuf>> {
        FilePath::find_config(name, git)
    }

    pub(crate) fn move_into_config(config: PathBuf) -> AppError<(PathBuf, Option<PathBuf>)> {
        FilePath::move_into_config(config)
    }

    pub(crate) fn names(
        exclude: Traversal,
        include: &Traversal,
        settings: (&FileRuleSet, &SkipConfig, NonZeroUsize),
        paths: &[FilePath],
    ) -> AppError<Vec<(FilePath, bool)>> {
        exclude.names(include, settings, paths)
    }

    pub(crate) fn read(path: FilePath) -> AppError<Source> {
        path.read()
    }

    pub(crate) fn read_if_text(
        path: FilePath,
        bom: char,
        binary_bytes: usize,
    ) -> AppError<Option<Source>> {
        path.read_if_text(bom, binary_bytes)
    }

    pub(crate) fn read_or_empty(path: FilePath) -> AppError<Source> {
        path.read_or_empty()
    }

    pub(crate) fn read_text(
        path: FilePath,
        bom: char,
        binary_bytes: usize,
    ) -> AppError<Option<Source>> {
        path.read_text(bom, binary_bytes)
    }

    pub(crate) fn save(source: Source) -> AppError<()> {
        source.path.save(&source.text)
    }

    pub(crate) fn walk(
        exclude: Traversal,
        picks: &[Traversal],
        settings: (&FileRuleSet, &SkipConfig, NonZeroUsize),
        paths: &[FilePath],
    ) -> AppError<Vec<FilePath>> {
        exclude.walk(picks, settings, paths)
    }

    pub(crate) fn write<Text>(path: FilePath, text: &Text) -> AppError<()>
    where
        Text: Display,
    {
        path.write(text)
    }
}
