use crate::model::{Format, Input, PruneFilter};

#[derive(Debug)]
pub struct SwapRequest {
    pub input: Input,
    pub filter: PruneFilter,
    pub format: Option<Format>,
}
