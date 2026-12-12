use crate::model::NameFault;
use crate::shared::{Display, Formatter, fmt};

#[derive(Clone, Copy, Debug)]
pub struct NameFaultText<'value>(pub &'value NameFault);

impl Display for NameFaultText<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self.0 {
            NameFault::Case { cases } => write!(f, "name is not {cases}"),
            NameFault::Chars { part } => write!(
                f,
                "name has \"{}\", which breaks on some systems",
                part.escape_debug()
            ),
            NameFault::Clash { other } => {
                write!(f, "name clashes with \"{other}\" on macOS or Windows")
            }
            NameFault::Forbidden { end } => write!(f, "end \".{end}\" is not allowed here"),
            NameFault::Long { bytes, limit } => {
                write!(f, "name is {bytes} bytes, over the limit of {limit}")
            }
            NameFault::LongPath { bytes, limit } => {
                write!(f, "path is {bytes} bytes, over the limit of {limit}")
            }
            NameFault::Nfc => write!(f, "name is not in NFC form"),
            NameFault::Reserved { stem } => write!(f, "\"{stem}\" is a reserved name on Windows"),
            NameFault::Scripts { word } => write!(f, "word \"{word}\" mixes scripts"),
            NameFault::Utf8 => write!(f, "name is not UTF-8"),
            NameFault::Word { word, kind } => write!(
                f,
                "word \"{word}\" can be {kind}, which is not allowed here"
            ),
        }
    }
}
