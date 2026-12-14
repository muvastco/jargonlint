use crate::model::LintResponse;
use crate::repo::{ConsoleRepo, FileRepo, SettingsRepo};

#[derive(Debug)]
pub struct WhereService;

impl WhereService {
    pub(crate) fn find() -> LintResponse {
        let defaults = match SettingsRepo::config() {
            Ok(defaults) => defaults,
            Err(error) => {
                ConsoleRepo::failed(error);
                return LintResponse::Broken;
            }
        };
        let done = FileRepo::exe()
            .and_then(|path| ConsoleRepo::print(&defaults.files, &format_args!("{path}\n")));
        match done {
            Ok(()) => LintResponse::Clean,
            Err(error) => {
                ConsoleRepo::failed(error);
                LintResponse::Failed(defaults.output.exit_failed)
            }
        }
    }
}
