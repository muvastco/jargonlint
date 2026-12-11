use crate::model::{InitRequest, PruneRequest, StripRequest, SwapRequest, TermRequest};

#[derive(Debug)]
pub enum Command {
    Init(InitRequest),
    Prune(PruneRequest),
    Strip(StripRequest),
    Swap(SwapRequest),
    Terms(TermRequest),
}
