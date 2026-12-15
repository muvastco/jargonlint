use crate::model::{AppError, FileConfig, RunError, Source};
use crate::repo::io::{Console, Log};
use crate::shared::{Display, FilePath};

#[derive(Debug)]
pub struct ConsoleRepo;

impl ConsoleRepo {
    pub(crate) fn cut(comments: usize, files: usize) {
        Log::cut(comments, files);
    }

    pub(crate) fn failed(error: RunError) {
        Log::failed(error);
    }

    pub fn init() {
        Log::init();
    }

    pub(crate) fn kept(path: &FilePath) {
        Log::kept(path);
    }

    pub(crate) fn print<Text>(files: &FileConfig, text: &Text) -> AppError<()>
    where
        Text: Display,
    {
        Console::write_stdout(
            FilePath::from(files.stdout.as_ref()),
            text,
            files.stdout_bytes,
        )
    }

    pub(crate) fn pruned(count: usize, path: &FilePath) {
        Log::pruned(count, path);
    }

    pub(crate) fn read_stdin(path: FilePath, bom: char, max: u64) -> AppError<Source> {
        Console::read_stdin(path, bom, max)
    }

    pub(crate) fn skipped(path: &FilePath) {
        Log::skipped(path);
    }

    pub(crate) fn to_prune(count: usize, path: &FilePath) {
        Log::to_prune(count, path);
    }

    pub(crate) fn wrote(count: usize, terms: usize, unused: usize, path: &FilePath) {
        Log::wrote(count, terms, unused, path);
    }
}
