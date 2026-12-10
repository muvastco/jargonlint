use crate::model::{InitRequest, PruneRequest, StripRequest, SwapRequest};

#[derive(Debug)]
pub enum Command {
    Init(InitRequest),
    Prune(PruneRequest),
    Strip(StripRequest),
    Swap(SwapRequest),
}
