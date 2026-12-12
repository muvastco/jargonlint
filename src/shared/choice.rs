use core::fmt::{self, Display, Write as _};

use crate::shared::StrBuf;

#[derive(Debug)]
pub(crate) struct Choice;

impl Choice {
    pub(crate) fn find<T, N>(
        all: &[T],
        name: fn(T) -> N,
        text: &str,
    ) -> Result<Option<T>, fmt::Error>
    where
        T: Copy,
        N: Display,
    {
        let mut named = StrBuf::new();
        for value in all {
            named.clear();
            write!(named, "{}", name(*value))?;
            if named.as_str() == text {
                return Ok(Some(*value));
            }
        }
        Ok(None)
    }

    pub(crate) fn list<T, N>(all: &[T], name: fn(T) -> N, out: &mut impl fmt::Write) -> fmt::Result
    where
        T: Copy,
        N: Display,
    {
        for (at, value) in all.iter().enumerate() {
            if at > usize::MIN {
                write!(out, ", ")?;
            }
            write!(out, "`{}`", name(*value))?;
        }
        Ok(())
    }
}
