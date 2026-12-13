use std::process::Command;

use crate::model::{AppError, RunError};
use crate::shared::{Cause, Str};

#[derive(Debug)]
pub(crate) struct Git;

impl Git {
    pub(crate) fn run(arguments: &[Str], last: Option<&str>) -> AppError<Str> {
        let Some((command, rest)) = arguments.split_first() else {
            return Ok(Str::from(<&str>::default()));
        };
        let output = Command::new(command.as_ref())
            .args(rest.iter().map(AsRef::<str>::as_ref))
            .args(last)
            .output()
            .map_err(|source| RunError::Git {
                source: Cause(Box::new(source)),
            })?;
        let read = |bytes: Vec<u8>| {
            Str::from_utf8(bytes).map_err(|source| RunError::Git {
                source: Cause(Box::new(source)),
            })
        };
        if !output.status.success() {
            return Err(RunError::GitFailed {
                text: Str::from(read(output.stderr)?.trim()),
            });
        }
        read(output.stdout)
    }
}
