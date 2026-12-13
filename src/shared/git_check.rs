use garde::Validate;

use crate::model::GitConfig;

#[derive(Debug, Validate)]
pub(crate) struct GitCheck {
    #[garde(range(min = 1))]
    max_subject_chars: usize,
}

impl GitCheck {
    pub(crate) const fn new(git: &GitConfig) -> Self {
        Self {
            max_subject_chars: git.commit.max_subject_chars,
        }
    }
}
