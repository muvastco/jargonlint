use crate::shared::Str;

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
