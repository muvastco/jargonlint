use garde::Validate;

use crate::model::SyntaxRuleSet;

#[derive(Debug, Validate)]
pub(crate) struct SyntaxCheck {
    #[garde(custom(|known: &bool, _context: &()| if *known {
        Ok(())
    } else {
        Err(garde::Error::new(format_args!("is not a key of rules.syntax.files")))
    }))]
    default: bool,
    #[garde(range(max = 1024))]
    nesting: usize,
}

impl SyntaxCheck {
    pub(crate) fn new(syntax_rules: &SyntaxRuleSet) -> Self {
        Self {
            default: syntax_rules.files.contains_key(&syntax_rules.default),
            nesting: syntax_rules.nesting,
        }
    }
}
