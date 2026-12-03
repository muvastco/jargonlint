use jargonlint::{LintCli, LintController, LintResponse, Log};

fn main() -> LintResponse {
    Log::init();
    LintController::lint(LintCli::request())
}
