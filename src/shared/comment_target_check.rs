use garde::Validate;

use crate::model::CommentTarget;
use crate::shared::length_check::LengthCheck;

#[derive(Debug, Validate)]
pub(crate) struct CommentTargetCheck {
    #[garde(length(min = 1))]
    check: LengthCheck,
    #[garde(length(min = 1))]
    form: LengthCheck,
    #[garde(length(min = 1))]
    kind: LengthCheck,
    #[garde(length(min = 1))]
    place: LengthCheck,
}

impl CommentTargetCheck {
    pub(crate) const fn new(target: &CommentTarget) -> Self {
        Self {
            check: LengthCheck::new(target.check.len()),
            form: LengthCheck::new(target.form.len()),
            kind: LengthCheck::new(target.kind.len()),
            place: LengthCheck::new(target.place.len()),
        }
    }
}
