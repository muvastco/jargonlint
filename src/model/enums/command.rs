use crate::model::{InitRequest, PruneRequest};

#[derive(Debug)]
pub enum Command {
    Init(InitRequest),
    Prune(PruneRequest),
}
