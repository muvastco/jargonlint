use core::borrow::Borrow;
use core::cmp::Ordering;
use core::fmt::{self, Display, Formatter};
use core::iter::Sum;
use core::ops::{Add, Div, Mul, Sub};
use core::str::FromStr;

use crate::model::{AppError, RunError};
use crate::shared::{RunFault, Str};

#[derive(Debug)]
pub struct Num(pub f64);

impl Num {
    pub(crate) fn finite(value: Option<f64>, text: impl FnOnce() -> Str) -> AppError<Self> {
        value
            .filter(|value| value.is_finite())
            .map(Self)
            .ok_or_else(|| RunError::NotFinite { text: text() })
    }

    pub fn round(&self, scale: &Self) -> Self {
        Self(Div::div(Mul::mul(self.0, scale.0).round(), scale.0))
    }

    pub fn sqrt(&self) -> Self {
        Self(self.0.sqrt())
    }
}

impl<Rhs: Borrow<Self>> Add<Rhs> for Num {
    type Output = Self;

    fn add(self, rhs: Rhs) -> Self {
        Self(Add::add(self.0, rhs.borrow().0))
    }
}

impl<Rhs: Borrow<Num>> Add<Rhs> for &Num {
    type Output = Num;

    fn add(self, rhs: Rhs) -> Num {
        Num(Add::add(self.0, rhs.borrow().0))
    }
}

impl Clone for Num {
    fn clone(&self) -> Self {
        Self(self.0)
    }
}

impl Display for Num {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        Display::fmt(&self.0, f)
    }
}

impl<Rhs: Borrow<Self>> Div<Rhs> for Num {
    type Output = Self;

    fn div(self, rhs: Rhs) -> Self {
        Self(Div::div(self.0, rhs.borrow().0))
    }
}

impl<Rhs: Borrow<Num>> Div<Rhs> for &Num {
    type Output = Num;

    fn div(self, rhs: Rhs) -> Num {
        Num(Div::div(self.0, rhs.borrow().0))
    }
}

impl Eq for Num {}

impl From<usize> for Num {
    fn from(value: usize) -> Self {
        Self(u32::try_from(value).map_or_else(|_| f64::from(u32::MAX), f64::from))
    }
}

impl FromStr for Num {
    type Err = RunFault;

    fn from_str(text: &str) -> Result<Self, RunFault> {
        Self::finite(text.parse().ok(), || Str::from(text)).map_err(RunFault)
    }
}

impl<Rhs: Borrow<Self>> Mul<Rhs> for Num {
    type Output = Self;

    fn mul(self, rhs: Rhs) -> Self {
        Self(Mul::mul(self.0, rhs.borrow().0))
    }
}

impl<Rhs: Borrow<Num>> Mul<Rhs> for &Num {
    type Output = Num;

    fn mul(self, rhs: Rhs) -> Num {
        Num(Mul::mul(self.0, rhs.borrow().0))
    }
}

impl Ord for Num {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.total_cmp(&other.0)
    }
}

impl PartialEq for Num {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other).is_eq()
    }
}

impl PartialOrd for Num {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<Rhs: Borrow<Self>> Sub<Rhs> for Num {
    type Output = Self;

    fn sub(self, rhs: Rhs) -> Self {
        Self(Sub::sub(self.0, rhs.borrow().0))
    }
}

impl<Rhs: Borrow<Num>> Sub<Rhs> for &Num {
    type Output = Num;

    fn sub(self, rhs: Rhs) -> Num {
        Num(Sub::sub(self.0, rhs.borrow().0))
    }
}

impl Sum for Num {
    fn sum<Iter>(iter: Iter) -> Self
    where
        Iter: Iterator<Item = Self>,
    {
        iter.fold(Self::from(usize::MIN), |total, value| total + value)
    }
}
