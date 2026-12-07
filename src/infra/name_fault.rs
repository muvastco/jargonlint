use core::fmt::{self, Display, Formatter};

use crate::model::Str;

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum NameFault {
    Case { cases: Str },
    Chars { part: Str },
    Clash { other: Str },
    Forbidden { end: Str },
    Long { bytes: usize, limit: usize },
    LongPath { bytes: usize, limit: usize },
    Nfc,
    Reserved { stem: Str },
    Scripts { word: Str },
    Utf8,
    Word { word: Str, kind: Str },
}

impl Display for NameFault {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Case { cases } => write!(f, "name is not {cases}"),
            Self::Chars { part } => write!(
                f,
                "name has \"{}\", which breaks on some systems",
                part.escape_debug()
            ),
            Self::Clash { other } => write!(f, "name clashes with \"{other}\" on macOS or Windows"),
            Self::Forbidden { end } => write!(f, "end \".{end}\" is not allowed here"),
            Self::Long { bytes, limit } => {
                write!(f, "name is {bytes} bytes, over the limit of {limit}")
            }
            Self::LongPath { bytes, limit } => {
                write!(f, "path is {bytes} bytes, over the limit of {limit}")
            }
            Self::Nfc => write!(f, "name is not in NFC form"),
            Self::Reserved { stem } => write!(f, "\"{stem}\" is a reserved name on Windows"),
            Self::Scripts { word } => write!(f, "word \"{word}\" mixes scripts"),
            Self::Utf8 => write!(f, "name is not UTF-8"),
            Self::Word { word, kind } => write!(
                f,
                "word \"{word}\" can be {kind}, which is not allowed here"
            ),
        }
    }
}
