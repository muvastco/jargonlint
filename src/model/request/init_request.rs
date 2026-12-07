use std::path::PathBuf;

#[derive(Debug)]
pub struct InitRequest {
    pub config: Option<PathBuf>,
}
