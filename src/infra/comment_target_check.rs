use garde::Validate;

use crate::infra::length_check::LengthCheck;
use crate::models::CommentTarget;

#[derive(Debug, Validate)]
pub(crate) struct CommentTargetCheck {
    #[garde(length(min = 1))]
    form: LengthCheck,
    #[garde(length(min = 1))]
    include: LengthCheck,
    #[garde(length(min = 1))]
    kind: LengthCheck,
    #[garde(length(min = 1))]
    place: LengthCheck,
}

impl CommentTargetCheck {
    pub(crate) const fn new(target: &CommentTarget) -> Self {
        Self {
            form: LengthCheck::new(target.form.len()),
            include: LengthCheck::new(target.include.len()),
            kind: LengthCheck::new(target.kind.len()),
            place: LengthCheck::new(target.place.len()),
        }
    }
}
