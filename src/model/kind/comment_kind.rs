pub(crate) const COMMENT_KINDS: &[CommentKind] = &[CommentKind::Doc, CommentKind::Plain];

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum CommentKind {
    Doc,
    Plain,
}
