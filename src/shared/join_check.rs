use garde::Validate;

use crate::model::Syntax;

#[derive(Debug, Validate)]
pub(crate) struct JoinCheck {
    #[garde(custom(|clean: &bool, _context: &()| if *clean {
        Ok(())
    } else {
        Err(garde::Error::new(format_args!("has a kind that is in syntax.grade too")))
    }))]
    join: bool,
}

impl JoinCheck {
    pub(crate) fn new(syntax: &Syntax) -> Self {
        Self {
            join: !syntax.join.iter().any(|kind| syntax.grade.contains(kind)),
        }
    }
}
