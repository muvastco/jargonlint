use crate::model::{AppError, FileRuleSet, Source};
use crate::shared::{Display, FilePath};

#[derive(Debug)]
pub struct ConsoleRepo;

impl ConsoleRepo {
    pub(crate) fn print<Text>(rules: &FileRuleSet, text: &Text) -> AppError<()>
    where
        Text: Display,
    {
        FilePath::from(rules.stdout.as_ref()).write_stdout(text, rules.stdout_bytes)
    }

    pub(crate) fn read_stdin(path: FilePath, bom: char, max: u64) -> AppError<Source> {
        path.read_stdin(bom, max)
    }
}
