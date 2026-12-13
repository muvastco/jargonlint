use garde::Validate;

use crate::model::Syntax;

#[derive(Debug, Validate)]
pub(crate) struct SyntaxCheck {
    #[garde(custom(|known: &bool, _context: &()| if *known {
        Ok(())
    } else {
        Err(garde::Error::new(format_args!("is not a key of syntax.files")))
    }))]
    default: bool,
    #[garde(custom(|clean: &bool, _context: &()| if *clean {
        Ok(())
    } else {
        Err(garde::Error::new(format_args!("has a kind that is in syntax.grade too")))
    }))]
    join: bool,
    #[garde(range(max = 1024))]
    nesting: usize,
}

impl SyntaxCheck {
    pub(crate) fn new(syntax: &Syntax) -> Self {
        Self {
            default: syntax.files.contains_key(&syntax.default),
            join: !syntax.join.iter().any(|kind| syntax.grade.contains(kind)),
            nesting: syntax.nesting,
        }
    }
}
