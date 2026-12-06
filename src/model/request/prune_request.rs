use crate::model::{Format, Input, PruneFilter};

#[derive(Debug)]
pub struct PruneRequest {
    pub input: Input,
    pub dry_run: bool,
    pub filter: PruneFilter,
    pub format: Option<Format>,
    pub uses: bool,
}
