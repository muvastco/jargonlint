use crate::model::{Command, LintRequest, LintResponse};
use crate::service::{
    GitService, InitService, LintService, PruneService, StripService, SwapService, TermService,
    WhereService,
};

#[derive(Debug)]
pub struct LintController;

impl LintController {
    pub fn lint(mut request: LintRequest) -> LintResponse {
        match request.command.take() {
            Some(Command::Branch(branch)) => GitService::branch(branch),
            Some(Command::Commit(commit)) => GitService::commit(commit),
            Some(Command::Init(init)) => InitService::init(init),
            Some(Command::Prune(prune)) => PruneService::prune(prune),
            Some(Command::Strip(strip)) => StripService::strip(strip),
            Some(Command::Swap(swap)) => SwapService::swap(swap),
            Some(Command::Terms(terms)) => TermService::terms(terms),
            Some(Command::Where) => WhereService::find(),
            None => LintService::lint(request),
        }
    }
}
