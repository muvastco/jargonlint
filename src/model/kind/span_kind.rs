pub(crate) const SPAN_KINDS: &[SpanKind] = &[
    SpanKind::Comment,
    SpanKind::Inline,
    SpanKind::Name,
    SpanKind::Quoted,
    SpanKind::Skip,
    SpanKind::Text,
];

pub(crate) const TEXT_KINDS: &[SpanKind] = &[
    SpanKind::Comment,
    SpanKind::Inline,
    SpanKind::Name,
    SpanKind::Quoted,
    SpanKind::Text,
];

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum SpanKind {
    Comment,
    Inline,
    Name,
    Quoted,
    Skip,
    Text,
}
