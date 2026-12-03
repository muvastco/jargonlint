use crate::infra::LintResponse;
use crate::models::{Command, LintRequest};
use crate::services::{InitService, LintService, PruneService};

#[derive(Debug)]
pub struct LintController;

impl LintController {
    pub fn lint(mut request: LintRequest) -> LintResponse {
        match request.command.take() {
            Some(Command::Init(init)) => InitService::init(init),
            Some(Command::Prune(prune)) => PruneService::prune(prune),
            None => LintService::lint(request),
        }
    }
}
