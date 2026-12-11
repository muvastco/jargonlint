use core::fmt::{self, Display, Formatter};

use serde::de::{Error, Unexpected, Visitor};

use crate::shared::Choice;

pub(crate) struct ChoiceSchema<'all, T, N>(pub &'all [T], pub fn(T) -> N);

impl<T, N> Visitor<'_> for ChoiceSchema<'_, T, N>
where
    T: Copy,
    N: Display,
{
    type Value = T;

    fn expecting(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(formatter, "one of ")?;
        Choice::list(self.0, self.1, formatter)
    }

    fn visit_str<E>(self, v: &str) -> Result<T, E>
    where
        E: Error,
    {
        Choice::find(self.0, self.1, v)
            .map_err(E::custom)?
            .ok_or_else(|| E::invalid_value(Unexpected::Str(v), &self))
    }
}
