use jargonlint::{Exit, LintCli, LintController, Log};

fn main() -> Exit {
    Log::init();
    Exit(LintController::lint(LintCli::request()))
}
