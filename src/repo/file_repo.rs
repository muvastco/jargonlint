use crate::infra::Report;
use crate::model::{AppError, FilePath, FileRuleSet, SkipConfig, Source, Traversal};

#[derive(Debug)]
pub struct FileRepo;

impl FileRepo {
    pub(crate) fn create(source: Source) -> AppError<FilePath> {
        source.path.create(&source.text)
    }

    pub(crate) fn names(
        exclude: Traversal,
        include: &Traversal,
        files: &FileRuleSet,
        config: &SkipConfig,
        paths: &[FilePath],
    ) -> AppError<Vec<(FilePath, bool)>> {
        exclude.names(include, files, config, paths)
    }

    pub(crate) fn read(path: FilePath) -> AppError<Source> {
        path.read()
    }

    pub(crate) fn read_if_text(path: FilePath, bom: char) -> AppError<Option<Source>> {
        path.read_if_text(bom)
    }

    pub(crate) fn read_or_empty(path: FilePath) -> AppError<Source> {
        path.read_or_empty()
    }

    pub(crate) fn read_text(path: FilePath, bom: char) -> AppError<Source> {
        path.read_text(bom)
    }

    pub(crate) fn save(source: Source) -> AppError<()> {
        source.path.save(&source.text)
    }

    pub(crate) fn walk(
        exclude: Traversal,
        picks: &[Traversal],
        files: &FileRuleSet,
        config: &SkipConfig,
        paths: &[FilePath],
    ) -> AppError<Vec<FilePath>> {
        exclude.walk(picks, files, config, paths)
    }

    pub(crate) fn write(path: FilePath, report: &Report<'_>) -> AppError<()> {
        path.write(report)
    }
}
