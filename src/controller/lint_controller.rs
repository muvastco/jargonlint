use crate::model::{Command, LintRequest};
use crate::service::{
    InitService, LintService, PruneService, StripService, SwapService, TermService,
};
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
            Some(Command::Terms(terms)) => TermService::terms(terms),
            None => LintService::lint(request),
        }
    }
}
