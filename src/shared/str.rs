use core::borrow::Borrow;
use core::convert::Infallible;
use core::fmt::{self, Display, Formatter};
use core::hash::Hash;
use core::ops::Deref;
use core::str::FromStr;
use std::string::FromUtf8Error;

use unicode_normalization::{UnicodeNormalization as _, is_nfc};

use crate::shared::StrBuf;

#[derive(Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Str(pub String);

impl Str {
    pub fn folded(text: &str) -> Self {
        Self(
            text.nfc()
                .flat_map(char::to_uppercase)
                .flat_map(char::to_lowercase)
                .collect(),
        )
    }

    pub fn from_utf8(bytes: Vec<u8>) -> Result<Self, FromUtf8Error> {
        String::from_utf8(bytes).map(Self)
    }

    pub fn lowercase(text: &str) -> Self {
        if !text.is_ascii() {
            return Self(text.chars().flat_map(char::to_lowercase).collect());
        }
        let mut lower = String::from(text);
        lower.make_ascii_lowercase();
        Self(lower)
    }

    pub fn nfc(text: &str) -> Option<Self> {
        (!is_nfc(text)).then(|| Self(text.nfc().collect()))
    }

    pub fn offset(whole: &str, part: &str) -> usize {
        part.as_ptr().addr().saturating_sub(whole.as_ptr().addr())
    }

    pub fn snippet(text: &str, chars: usize, ellipsis: char) -> Self {
        let mut short = StrBuf::new();
        text.chars().take(chars).for_each(|ch| short.push(ch));
        if text.chars().count() > chars {
            short.push(ellipsis);
        }
        short.take()
    }

    pub(crate) fn utf16(bytes: Vec<u8>, bom: char) -> Vec<u8> {
        [u16::from_le_bytes, u16::from_be_bytes]
            .into_iter()
            .find_map(|order| {
                let (pairs, rest) = bytes.as_chunks::<{ size_of::<u16>() }>();
                if !rest.is_empty() {
                    return None;
                }
                let mut chars = char::decode_utf16(pairs.iter().copied().map(order));
                if chars.next()?.ok()? != bom {
                    return None;
                }
                chars.collect::<Result<String, _>>().ok()
            })
            .map_or(bytes, String::into_bytes)
    }
}

impl AsRef<str> for Str {
    fn as_ref(&self) -> &str {
        self.0.as_str()
    }
}

impl Borrow<str> for Str {
    fn borrow(&self) -> &str {
        self.0.as_str()
    }
}

impl Clone for Str {
    fn clone(&self) -> Self {
        Self(String::from(self.0.as_str()))
    }
}

impl Deref for Str {
    type Target = str;

    fn deref(&self) -> &str {
        self.0.as_str()
    }
}

impl Display for Str {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        Display::fmt(&self.0, f)
    }
}

impl From<Box<str>> for Str {
    fn from(text: Box<str>) -> Self {
        Self(String::from(text))
    }
}

impl From<&str> for Str {
    fn from(text: &str) -> Self {
        Self(String::from(text))
    }
}

impl FromStr for Str {
    type Err = Infallible;

    fn from_str(text: &str) -> Result<Self, Infallible> {
        Ok(Self::from(text))
    }
}

impl PartialEq<str> for Str {
    fn eq(&self, other: &str) -> bool {
        self.0 == other
    }
}
