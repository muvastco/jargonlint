use core::fmt::{self, Display, Formatter};

use crate::models::FilePath;

#[derive(Debug)]
pub struct FileList<'run>(pub &'run [FilePath]);

impl Display for FileList<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        for path in self.0 {
            writeln!(f, "{path}")?;
        }
        Ok(())
    }
}
