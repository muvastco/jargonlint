use core::fmt::{self, Display, Formatter};

use crate::model::SpanKind;

#[derive(Clone, Copy, Debug)]
pub(crate) struct SpanKindName(pub SpanKind);

impl Display for SpanKindName {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self.0 {
            SpanKind::Comment => write!(f, "comment"),
            SpanKind::Inline => write!(f, "inline"),
            SpanKind::Name => write!(f, "name"),
            SpanKind::Quoted => write!(f, "string"),
            SpanKind::Skip => write!(f, "none"),
            SpanKind::Text => write!(f, "text"),
        }
    }
}
