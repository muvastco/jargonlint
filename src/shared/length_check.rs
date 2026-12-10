use garde::rules::length::HasSimpleLength;

#[derive(Debug)]
pub(crate) struct LengthCheck(usize);

impl LengthCheck {
    pub(crate) const fn new(length: usize) -> Self {
        Self(length)
    }
}

impl HasSimpleLength for LengthCheck {
    fn length(&self) -> usize {
        self.0
    }
}
