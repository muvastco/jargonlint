use std::process::{ExitCode, Termination};

#[derive(Clone, Copy, Debug)]
pub enum LintResponse {
    Broken,
    Clean,
    Failed(u8),
    Hits,
}

impl Termination for LintResponse {
    fn report(self) -> ExitCode {
        match self {
            Self::Clean => ExitCode::SUCCESS,
            Self::Broken | Self::Hits => ExitCode::FAILURE,
            Self::Failed(code) => ExitCode::from(code),
        }
    }
}
