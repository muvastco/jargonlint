use crate::model::{Command, LintRequest};
use crate::service::{InitService, LintService, PruneService, StripService, SwapService};
use crate::shared::LintResponse;

#[derive(Debug)]
pub struct LintController;

impl LintController {
    pub fn lint(mut request: LintRequest) -> LintResponse {
        match request.command.take() {
            Some(Command::Init(init)) => InitService::init(init),
            Some(Command::Prune(prune)) => PruneService::prune(prune),
            Some(Command::Strip(strip)) => StripService::strip(strip),
            Some(Command::Swap(swap)) => SwapService::swap(swap),
            None => LintService::lint(request),
        }
    }
}
