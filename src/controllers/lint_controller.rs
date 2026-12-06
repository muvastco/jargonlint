use crate::infra::LintResponse;
use crate::models::{Command, LintRequest};
use crate::services::{InitService, LintService, PruneService, StripService};

#[derive(Debug)]
pub struct LintController;

impl LintController {
    pub fn lint(mut request: LintRequest) -> LintResponse {
        match request.command.take() {
            Some(Command::Init(init)) => InitService::init(init),
            Some(Command::Prune(prune)) => PruneService::prune(prune),
            Some(Command::Strip(strip)) => StripService::strip(strip),
            None => LintService::lint(request),
        }
    }
}
