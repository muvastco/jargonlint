use crate::model::{AppError, FilePath, Source, Str, Tally};
use crate::shared::{FileList, Report, SwapReport, TermReport};

#[derive(Debug)]
pub struct ConsoleRepo;

impl ConsoleRepo {
    pub(crate) fn files(path: FilePath, files: &FileList<'_>) -> AppError<()> {
        path.write_stdout(files)
    }

    pub(crate) fn read_stdin(path: FilePath, bom: char) -> AppError<Source> {
        path.read_stdin(bom)
    }

    pub(crate) fn stdout(path: FilePath, report: &Report<'_>) -> AppError<()> {
        path.write_stdout(report)
    }

    pub(crate) fn swaps(path: FilePath, report: &SwapReport<'_>) -> AppError<()> {
        path.write_stdout(report)
    }

    pub(crate) fn tally(path: FilePath, tally: &Tally<'_>) -> AppError<()> {
        path.write_stdout(tally)
    }

    pub(crate) fn terms(path: FilePath, report: &TermReport<'_>) -> AppError<()> {
        path.write_stdout(report)
    }

    pub(crate) fn text(path: FilePath, text: &Str) -> AppError<()> {
        path.write_stdout(text)
    }
}
