use core::fmt::{Display, Write as _};
use std::ffi::OsStr;

use clap::builder::{PossibleValue, PossibleValuesParser, TypedValueParser};
use clap::error::ErrorKind;
use clap::{Arg, Command, Error};

use crate::model::StrBuf;
use crate::shared::Choice;

#[derive(Debug)]
pub(crate) struct ChoiceCli<T: 'static, N>(pub &'static [T], pub fn(T) -> N);

impl<T, N> Clone for ChoiceCli<T, N> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T, N> Copy for ChoiceCli<T, N> {}

impl<T, N> TypedValueParser for ChoiceCli<T, N>
where
    T: Copy + Send + Sync + 'static,
    N: Display + 'static,
{
    type Value = T;

    fn parse_ref(&self, cmd: &Command, arg: Option<&Arg>, value: &OsStr) -> Result<T, Error> {
        let names = self.possible_values().into_iter().flatten();
        let name = PossibleValuesParser::new(names).parse_ref(cmd, arg, value)?;
        Choice::find(self.0, self.1, &name)
            .ok()
            .flatten()
            .ok_or_else(|| Error::raw(ErrorKind::InvalidValue, name))
    }

    fn possible_values(&self) -> Option<Box<dyn Iterator<Item = PossibleValue> + '_>> {
        Some(Box::new(self.0.iter().filter_map(|value| {
            let mut name = StrBuf::new();
            write!(name, "{}", (self.1)(*value)).ok()?;
            Some(PossibleValue::new(name.0))
        })))
    }
}
