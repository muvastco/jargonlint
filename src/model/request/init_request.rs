use crate::shared::PathBuf;

#[derive(Debug)]
pub struct InitRequest {
    pub config: Option<PathBuf>,
}
