use garde::Validate;

use crate::infra::formulas_check::FormulasCheck;
use crate::infra::name_rules_check::NameRulesCheck;
use crate::infra::prune_check::PruneCheck;
use crate::infra::syllables_check::SyllablesCheck;
use crate::infra::syntax_check::SyntaxCheck;
use crate::infra::text_check::TextCheck;
use crate::model::RuleSet;

#[derive(Debug, Validate)]
pub(crate) struct RulesCheck {
    #[garde(dive)]
    formulas: FormulasCheck,
    #[garde(dive)]
    path: NameRulesCheck,
    #[garde(dive)]
    prune: PruneCheck,
    #[garde(range(min = 1.0_f64))]
    rounding_scale: f64,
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
            formulas: FormulasCheck::new(&rules.formulas),
            path: NameRulesCheck::new(&rules.path),
            prune: PruneCheck::new(&rules.prune),
            rounding_scale: rules.rounding_scale.0,
            syllables: SyllablesCheck::new(&rules.syllables),
            syntax: SyntaxCheck::new(&rules.syntax),
            words: TextCheck::new(&rules.words),
        }
    }
}
