use jargonlint::{ConsoleRepo, Exit, LintCli, LintController};

fn main() -> Exit {
    ConsoleRepo::init();
    Exit(LintController::lint(LintCli::request()))
}
