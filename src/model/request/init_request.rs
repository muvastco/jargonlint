use crate::model::PathBuf;

#[derive(Debug)]
pub struct InitRequest {
    pub config: Option<PathBuf>,
}
