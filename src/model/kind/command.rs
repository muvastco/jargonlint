use crate::model::{
    BranchRequest, CommitRequest, InitRequest, PruneRequest, StripRequest, SwapRequest, TermRequest,
};

#[derive(Debug)]
pub enum Command {
    Branch(BranchRequest),
    Commit(CommitRequest),
    Init(InitRequest),
    Prune(PruneRequest),
    Strip(StripRequest),
    Swap(SwapRequest),
    Terms(TermRequest),
    Where,
}
