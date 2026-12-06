use crate::infra::Report;
use crate::models::{AppError, FilePath, FileRules, Files, Source, Traversal};

#[derive(Debug)]
pub struct FileRepo;

impl FileRepo {
    pub(crate) fn create(source: Source) -> AppError<FilePath> {
        source.path.create(&source.text)
    }

    pub(crate) fn names(
        exclude: Traversal,
        include: &Traversal,
        files: &FileRules,
        config: &Files,
        paths: &[FilePath],
    ) -> AppError<Vec<(FilePath, bool)>> {
        exclude.names(include, files, config, paths)
    }

    pub(crate) fn read(path: FilePath) -> AppError<Source> {
        path.read()
    }

    pub(crate) fn read_or_empty(path: FilePath) -> AppError<Source> {
        path.read_or_empty()
    }

    pub(crate) fn read_text(path: FilePath, bom: char) -> AppError<Source> {
        path.read_text(bom)
    }

    pub(crate) fn save(source: Source) -> AppError<()> {
        source.path.write(&source.text)
    }

    pub(crate) fn walk(
        exclude: Traversal,
        include: &Traversal,
        files: &FileRules,
        config: &Files,
        paths: &[FilePath],
    ) -> AppError<Vec<FilePath>> {
        exclude.walk(include, files, config, paths)
    }

    pub(crate) fn write(path: FilePath, report: &Report<'_>) -> AppError<()> {
        path.write(report)
    }
}
