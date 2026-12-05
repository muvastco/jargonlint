use garde::Validate;

use crate::models::SyntaxRules;

#[derive(Debug, Validate)]
pub(crate) struct SyntaxCheck {
    #[garde(range(max = 1024))]
    nesting: usize,
}

impl SyntaxCheck {
    pub(crate) const fn new(syntax_rules: &SyntaxRules) -> Self {
        Self {
            nesting: syntax_rules.nesting,
        }
    }
}
