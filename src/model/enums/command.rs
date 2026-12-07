use crate::model::{InitRequest, PruneRequest, StripRequest};

#[derive(Debug)]
pub enum Command {
    Init(InitRequest),
    Prune(PruneRequest),
    Strip(StripRequest),
}
