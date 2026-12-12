use crate::shared::{Display, FilePath, Formatter, fmt};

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
