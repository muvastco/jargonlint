use garde::Validate;

use crate::model::RuleSet;
use crate::shared::files_check::FilesCheck;
use crate::shared::formulas_check::FormulasCheck;
use crate::shared::name_rules_check::NameRulesCheck;
use crate::shared::prune_check::PruneCheck;
use crate::shared::syllables_check::SyllablesCheck;
use crate::shared::syntax_check::SyntaxCheck;
use crate::shared::text_check::TextCheck;

#[derive(Debug, Validate)]
pub(crate) struct RulesCheck {
    #[garde(dive)]
    files: FilesCheck,
    #[garde(dive)]
    formulas: FormulasCheck,
    #[garde(dive)]
    path: NameRulesCheck,
    #[garde(dive)]
    prune: PruneCheck,
    #[garde(range(min = 1.0_f64))]
    rounding_scale: f64,
    #[garde(range(max = 1_000_000_000))]
    stdout_bytes: usize,
    #[garde(dive)]
    syllables: SyllablesCheck,
    #[garde(dive)]
    syntax: SyntaxCheck,
    #[garde(dive)]
    words: TextCheck,
}

impl RulesCheck {
    pub(crate) fn new(rules: &RuleSet) -> Self {
        Self {
            files: FilesCheck::new(&rules.files),
            formulas: FormulasCheck::new(&rules.formulas),
            path: NameRulesCheck::new(&rules.path),
            prune: PruneCheck::new(&rules.prune),
            rounding_scale: rules.rounding_scale.0,
            stdout_bytes: rules.files.stdout_bytes,
            syllables: SyllablesCheck::new(&rules.syllables),
            syntax: SyntaxCheck::new(&rules.syntax),
            words: TextCheck::new(&rules.words),
        }
    }
}
