use core::fmt::Display;
use std::io::{self, BufWriter, Read as _, Write as _};

use crate::model::{AppError, RunError, Source};
use crate::repo::io::Storage;
use crate::shared::{Cause, FilePath, Str};

#[derive(Debug)]
pub(crate) struct Console;

impl Console {
    pub(crate) fn read_stdin(path: FilePath, bom: char, max: u64) -> AppError<Source> {
        let mut bytes = Vec::with_capacity(usize::MIN);
        let read = io::stdin()
            .take(max.saturating_add(u64::from(true)))
            .read_to_end(&mut bytes);
        if read.is_ok() && u64::try_from(bytes.len()).map_or(true, |len| len > max) {
            return Err(RunError::TooBig { path, max });
        }
        Storage::decode(path, read.map(|_| Str::utf16(bytes, bom)))
    }

    pub(crate) fn write_stdout<Text>(path: FilePath, report: &Text, bytes: usize) -> AppError<()>
    where
        Text: Display,
    {
        let mut out = BufWriter::with_capacity(bytes, io::stdout().lock());
        write!(out, "{report}")
            .and_then(|()| out.flush())
            .or_else(|error| {
                (error.kind() == io::ErrorKind::BrokenPipe)
                    .then_some(())
                    .ok_or(error)
            })
            .map_err(|source| RunError::Write {
                path,
                source: Cause(Box::new(source)),
            })
    }
}
