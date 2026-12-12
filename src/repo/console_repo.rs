use crate::model::{AppError, FileRuleSet, Source};
use crate::shared::{FileList, FilePath, Report, Str, SwapReport, Tally, TermReport};

#[derive(Debug)]
pub struct ConsoleRepo;

impl ConsoleRepo {
    pub(crate) fn files(rules: &FileRuleSet, files: &FileList<'_>) -> AppError<()> {
        FilePath::from(rules.stdout.as_ref()).write_stdout(files, rules.stdout_bytes)
    }

    pub(crate) fn read_stdin(path: FilePath, bom: char, max: u64) -> AppError<Source> {
        path.read_stdin(bom, max)
    }

    pub(crate) fn stdout(rules: &FileRuleSet, report: &Report<'_>) -> AppError<()> {
        FilePath::from(rules.stdout.as_ref()).write_stdout(report, rules.stdout_bytes)
    }

    pub(crate) fn swaps(rules: &FileRuleSet, report: &SwapReport<'_>) -> AppError<()> {
        FilePath::from(rules.stdout.as_ref()).write_stdout(report, rules.stdout_bytes)
    }

    pub(crate) fn tally(rules: &FileRuleSet, tally: &Tally<'_>) -> AppError<()> {
        FilePath::from(rules.stdout.as_ref()).write_stdout(tally, rules.stdout_bytes)
    }

    pub(crate) fn terms(rules: &FileRuleSet, report: &TermReport<'_>) -> AppError<()> {
        FilePath::from(rules.stdout.as_ref()).write_stdout(report, rules.stdout_bytes)
    }

    pub(crate) fn text(rules: &FileRuleSet, text: &Str) -> AppError<()> {
        FilePath::from(rules.stdout.as_ref()).write_stdout(text, rules.stdout_bytes)
    }
}
