use std::process::ExitCode;
use std::process::Termination;

use crate::model::LintResponse;

#[derive(Clone, Copy, Debug)]
pub struct Exit(pub LintResponse);

impl Termination for Exit {
    fn report(self) -> ExitCode {
        match self.0 {
            LintResponse::Clean => ExitCode::SUCCESS,
            LintResponse::Broken | LintResponse::Hits => ExitCode::FAILURE,
            LintResponse::Failed(code) => ExitCode::from(code),
        }
    }
}
